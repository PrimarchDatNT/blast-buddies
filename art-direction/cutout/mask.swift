import Foundation
import Vision
import CoreImage
import ImageIO
import UniformTypeIdentifiers

// usage: mask IN.png OUT_MASK.png  -> greyscale soft mask of every foreground instance
let args = CommandLine.arguments
let url = URL(fileURLWithPath: args[1])
let handler = VNImageRequestHandler(url: url)
let req = VNGenerateForegroundInstanceMaskRequest()
try handler.perform([req])
guard let obs = req.results?.first else { print("no foreground"); exit(1) }
print("instances:", obs.allInstances.count)
let buf = try obs.generateScaledMaskForImage(forInstances: obs.allInstances, from: handler)
let ci = CIImage(cvPixelBuffer: buf)
let ctx = CIContext()
let out = URL(fileURLWithPath: args[2])
try ctx.writePNGRepresentation(of: ci, to: out, format: .L8, colorSpace: CGColorSpace(name: CGColorSpace.linearGray)!)
print("wrote", out.path, ci.extent)
