// The game's public address: hands every request, the WebSocket included, to
// the server on the desktop through its tunnel.
export default {
  async fetch(request, env) {
    const { pathname, search } = new URL(request.url);
    try {
      return await env.DESKTOP.fetch(new Request(`http://desktop${pathname}${search}`, request));
    } catch (e) {
      console.error(String(e));
      return new Response('Máy chủ game đang tắt hoặc đang cập nhật. Đợi một chút rồi tải lại trang.', {
        status: 503,
        headers: { 'content-type': 'text/plain; charset=utf-8', 'retry-after': '30' },
      });
    }
  },
};
