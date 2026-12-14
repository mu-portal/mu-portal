// A known GPU load for `run.sh gpu`: a blur of a large image with Core Image on Metal, again and
// again for the given number of seconds. It shows that the utilization counter reacts to GPU work.
import CoreImage
import Foundation
import Metal

let seconds = Double(CommandLine.arguments.dropFirst().first ?? "8") ?? 8
guard let device = MTLCreateSystemDefaultDevice() else { fatalError("no Metal device") }
let context = CIContext(mtlDevice: device)
let extent = CGRect(x: 0, y: 0, width: 4096, height: 4096)
let source = CIImage(color: CIColor(red: 0.9, green: 0.4, blue: 0.2)).cropped(to: extent)
let end = Date().addingTimeInterval(seconds)
var passes = 0
while Date() < end {
    let blurred = source.applyingGaussianBlur(sigma: Double(20 + passes % 40)).cropped(to: extent)
    _ = context.createCGImage(blurred, from: extent)
    passes += 1
}
print("gpu-control: \(passes) passes in \(Int(seconds)) s")
