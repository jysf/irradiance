import CoreImage
import Foundation
// Neutral linear Apple RAW render to 32-bit float gray; writes raw floats.
let a = CommandLine.arguments
let f = CIRAWFilter(imageURL: URL(fileURLWithPath: a[1]))!
FileHandle.standardError.write("decoder \(f.decoderVersion.rawValue) supported \(f.supportedDecoderVersions.map{$0.rawValue}) native \(f.nativeSize) lensSup \(f.isLensCorrectionSupported) lens \(f.isLensCorrectionEnabled) be \(f.baselineExposure) sb \(f.shadowBias) boost \(f.boostAmount) nrSup \(f.isLuminanceNoiseReductionSupported) sharpSup \(f.isSharpnessSupported)\n".data(using:.utf8)!)
f.baselineExposure = 0; f.shadowBias = 0; f.boostAmount = 0; f.boostShadowAmount = 0; f.isGamutMappingEnabled = false
if #available(macOS 15.0, *) { }
if f.isLensCorrectionSupported { f.isLensCorrectionEnabled = (a[3] == "lens") }
let im = f.outputImage!
let r = im.extent.integral
let cs = CGColorSpace(name: CGColorSpace.extendedLinearGray)!
let ctx = CIContext(options: [.workingColorSpace: CGColorSpace(name: CGColorSpace.extendedLinearSRGB)!, .workingFormat: CIFormat.RGBAf])
let w = Int(r.width), h = Int(r.height)
var b = [Float](repeating: 0, count: w*h)
let reps = a.count > 4 ? Int(a[4])! : 1
for _ in 0..<reps {
let t = Date()
b.withUnsafeMutableBytes { ctx.render(im, toBitmap: $0.baseAddress!, rowBytes: w*4, bounds: r, format: .Lf, colorSpace: cs) }
FileHandle.standardError.write("extent \(r) render \(Date().timeIntervalSince(t)) s\n".data(using:.utf8)!)
}
if a[2] != "-" { try! b.withUnsafeBytes { Data($0) }.write(to: URL(fileURLWithPath: a[2])) }
print("\(w) \(h)")
