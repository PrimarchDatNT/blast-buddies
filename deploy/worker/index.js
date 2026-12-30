// The game's public address. The game itself, the WebSocket, goes to the server on
// the desktop through its tunnel. The page's files come from Cloudflare: each crosses
// the tunnel once and is kept in KV under the hash of what is in it.
//
// The way from a player to *.workers.dev can be very slow (0.1 to 0.7 MB/s measured
// where *.pages.dev gave 4 to 7), so the big files, pictures, music and font, lie on
// Cloudflare Pages too (art.sh), and players are sent there. What Pages does not have,
// or a player could not get there (?here), comes from KV. The secret ART is the address
// of the Pages project; without it nobody is sent anywhere.
//
// The release says which files it has, and their hashes, in files.json (made in
// .github/workflows/deploy.yml). What is not in there goes to the desktop.

const LIST_MS = 3000; // how long a list of files is used before it is asked for again
const KEEP_S = 60 * 86400; // files of releases long gone leave KV by themselves

const ART_MS = 60_000; // the same for what Pages has
const BIG = /^\/assets\/.+(\.(?:webp|mp3|ttf))$/;

let list = { at: 0, files: null };
let art = { at: 0, names: null };
// what this instance has put in KV: a miss goes on being a miss there for a minute
const put = new Set();

const desktop = (env, request, path) => env.DESKTOP.fetch(new Request(`http://desktop${path}`, request));

/** The files of the release that runs now: path → SHA-256. None if it has no list. */
function files(env) {
  if (Date.now() - list.at > LIST_MS) {
    const asked = env.DESKTOP.fetch('http://desktop/files.json').then((r) => (r.ok ? r.json() : {}));
    list = { at: Date.now(), files: asked };
    // a failure is not remembered
    asked.catch(() => { if (list.files === asked) list.at = 0; });
  }
  return list.files;
}

/** What lies on Pages, by name: hash and ending. Nothing while it does not answer. */
function onPages(env) {
  if (Date.now() - art.at > ART_MS) {
    const asked = fetch(`${env.ART}/list.json`, { signal: AbortSignal.timeout(2000) }).then((r) => (r.ok ? r.json() : []));
    art = { at: Date.now(), names: asked.then((names) => new Set(names)).catch((e) => (console.error(String(e)), new Set())) };
  }
  return art.names;
}

async function sha256(bytes) {
  const d = await crypto.subtle.digest('SHA-256', bytes);
  return [...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

/** Puts a file in KV, if it came whole and is the one the list means. */
async function keep(env, hash, response) {
  if (put.has(hash)) return;
  const bytes = await response.arrayBuffer();
  if ((await sha256(bytes)) !== hash) return console.error(`${hash}: other bytes came`);
  await env.FILES.put(hash, bytes, { expirationTtl: KEEP_S, metadata: { type: response.headers.get('content-type') } });
  put.add(hash);
}

async function file(request, env, ctx, path, hash) {
  // The browser asks each time whether its copy is still good, and is told so from here
  const headers = { etag: `"${hash}"`, 'cache-control': 'no-cache' };
  if ((request.headers.get('if-none-match') ?? '').includes(hash)) return new Response(null, { status: 304, headers });
  const [, ending] = BIG.exec(path) ?? [];
  if (env.ART && ending && !new URL(request.url).searchParams.has('here') && (await onPages(env)).has(hash + ending)) {
    return new Response(null, { status: 302, headers: { location: `${env.ART}/${hash}${ending}`, 'cache-control': 'no-cache', 'x-from': 'pages' } });
  }
  // KV failing, or its daily limit reached, only makes it slow again
  const kept = await env.FILES.getWithMetadata(hash, { type: 'stream' }).catch((e) => console.error(String(e)));
  if (kept?.value) return new Response(kept.value, { headers: { ...headers, 'content-type': kept.metadata?.type ?? 'application/octet-stream', 'x-from': 'kv' } });
  const r = await desktop(env, new Request(request.url), path);
  if (r.status !== 200) return r;
  ctx.waitUntil(keep(env, hash, r.clone()).catch((e) => console.error(String(e))));
  return new Response(r.body, { headers: { ...headers, 'content-type': r.headers.get('content-type') ?? 'application/octet-stream', 'x-from': 'desktop' } });
}

export default {
  async fetch(request, env, ctx) {
    const { pathname, search } = new URL(request.url);
    try {
      if (request.method === 'GET' && pathname !== '/ws' && !request.headers.has('range')) {
        const hash = (await files(env))[pathname === '/' ? 'index.html' : pathname.slice(1)];
        if (typeof hash === 'string') return await file(request, env, ctx, pathname, hash);
      }
      return await desktop(env, request, pathname + search);
    } catch (e) {
      console.error(String(e));
      return new Response('Máy chủ game đang tắt hoặc đang cập nhật. Đợi một chút rồi tải lại trang.', {
        status: 503,
        headers: { 'content-type': 'text/plain; charset=utf-8', 'retry-after': '30' },
      });
    }
  },
};
