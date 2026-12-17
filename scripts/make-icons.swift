// Draws the Rusty Marko app icon (assets/icon/rusty-marko.svg) as a PNG.
//
//   swift scripts/make-icons.swift <out.png> <size> <full|macos>
//
// "full" fills the whole square, for Windows, Linux and the window icon. "macos" follows Apple's
// icon grid: the rounded square is 824/1024 of the canvas, centered, with a soft shadow below.
// Used by scripts/make-icons.sh; the shapes must stay the same as in the SVG.
import AppKit

let args = CommandLine.arguments
guard args.count == 4, let size = Int(args[2]), ["full", "macos"].contains(args[3]) else {
    FileHandle.standardError.write("usage: make-icons.swift <out.png> <size> <full|macos>\n".data(using: .utf8)!)
    exit(2)
}
let macos = args[3] == "macos"

func color(_ hex: UInt32) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
}

let px = CGFloat(size)
let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                    space: CGColorSpace(name: CGColorSpace.sRGB)!,
                    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
// SVG coordinates: origin top left, y down.
ctx.translateBy(x: 0, y: px)
ctx.scaleBy(x: 1, y: -1)

// Where the 100×100 drawing goes.
let inset: CGFloat = macos ? px * 100 / 1024 : 0
let scale = (px - 2 * inset) / 100
ctx.translateBy(x: inset, y: inset)
ctx.scaleBy(x: scale, y: scale)

let square = CGPath(roundedRect: CGRect(x: 0, y: 0, width: 100, height: 100),
                    cornerWidth: 22, cornerHeight: 22, transform: nil)
if macos {
    ctx.saveGState()
    // y is flipped, so a positive offset in device space points up: shadow goes down.
    ctx.setShadow(offset: CGSize(width: 0, height: -1.2 * scale), blur: 2.5 * scale,
                  color: CGColor(srgbRed: 0, green: 0, blue: 0, alpha: 0.35))
    ctx.addPath(square)
    ctx.setFillColor(color(0x1E2126))
    ctx.fillPath()
    ctx.restoreGState()
} else {
    ctx.addPath(square)
    ctx.setFillColor(color(0x1E2126))
    ctx.fillPath()
}

func stroke(_ lines: [(CGFloat, CGFloat, CGFloat, CGFloat)], _ hex: UInt32) {
    for (x1, y1, x2, y2) in lines {
        ctx.move(to: CGPoint(x: x1, y: y1))
        ctx.addLine(to: CGPoint(x: x2, y: y2))
    }
    ctx.setStrokeColor(color(hex))
    ctx.setLineWidth(9)
    ctx.setLineCap(.round)
    ctx.strokePath()
}
stroke([(43, 22, 36, 78), (65, 22, 58, 78)], 0x6CC4F2)
stroke([(25, 40, 78, 40), (22, 60, 75, 60)], 0x7FE0BE)

let rep = NSBitmapImageRep(cgImage: ctx.makeImage()!)
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[1]))
