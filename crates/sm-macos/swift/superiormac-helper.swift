import AppKit
import Foundation
import Vision

@main
struct SuperiorMacHelper {
    static func main() {
        let args = CommandLine.arguments
        guard args.count >= 2 else {
            fputs("Usage: superiormac-helper <media-daemon|ocr|color-picker> [args...]\n", stderr)
            exit(2)
        }
        switch args[1] {
        case "media-daemon":
            runMediaDaemon()
        case "ocr":
            guard args.count >= 3 else {
                fputs("Usage: superiormac-helper ocr <image_path> [langs]\n", stderr)
                exit(2)
            }
            let langs = args.count >= 4 ? args[3] : ""
            runVisionOCR(imagePath: args[2], languagesCSV: langs)
        case "color-picker":
            runColorPicker()
        default:
            fputs("Unknown subcommand: \(args[1])\n", stderr)
            exit(2)
        }
    }

    // MARK: - Universal MediaRemote Now Playing Daemon

    static func runMediaDaemon() {
        guard let h = dlopen("/System/Library/PrivateFrameworks/MediaRemote.framework/MediaRemote", RTLD_NOW) else {
            exit(1)
        }

        typealias GetInfoFn = @convention(c) (DispatchQueue, @escaping (NSDictionary?) -> Void) -> Void
        typealias GetIsPlayingFn = @convention(c) (DispatchQueue, @escaping (Bool) -> Void) -> Void
        typealias GetPidFn = @convention(c) (DispatchQueue, @escaping (Int32) -> Void) -> Void
        typealias SendCmdFn = @convention(c) (UInt32, NSDictionary?) -> Bool

        guard let sInfo = dlsym(h, "MRMediaRemoteGetNowPlayingInfo"),
              let sPlay = dlsym(h, "MRMediaRemoteGetNowPlayingApplicationIsPlaying"),
              let sPid = dlsym(h, "MRMediaRemoteGetNowPlayingApplicationPID"),
              let sCmd = dlsym(h, "MRMediaRemoteSendCommand")
        else {
            exit(1)
        }

        let getInfo = unsafeBitCast(sInfo, to: GetInfoFn.self)
        let getIsPlaying = unsafeBitCast(sPlay, to: GetIsPlayingFn.self)
        let getPid = unsafeBitCast(sPid, to: GetPidFn.self)
        let sendCmd = unsafeBitCast(sCmd, to: SendCmdFn.self)

        let workQ = DispatchQueue(label: "superiormac.mediaremote.poll")
        var lastArtId = ""
        var cachedArtDataUrl: String? = nil

        func emitSnapshot() {
            let g = DispatchGroup()
            var infoDict: NSDictionary? = nil
            var playingFlag = false
            var pidVal: Int32 = 0

            g.enter()
            getInfo(workQ) { d in
                infoDict = d
                g.leave()
            }
            g.enter()
            getIsPlaying(workQ) { p in
                playingFlag = p
                g.leave()
            }
            g.enter()
            getPid(workQ) { p in
                pidVal = p
                g.leave()
            }

            _ = g.wait(timeout: .now() + 1.0)

            guard let d = infoDict,
                  let title = d["kMRMediaRemoteNowPlayingInfoTitle"] as? String,
                  !title.isEmpty
            else {
                print("null")
                fflush(stdout)
                return
            }

            let artist = (d["kMRMediaRemoteNowPlayingInfoArtist"] as? String) ?? ""
            let album = (d["kMRMediaRemoteNowPlayingInfoAlbum"] as? String) ?? ""
            let duration = (d["kMRMediaRemoteNowPlayingInfoDuration"] as? Double) ?? 0.0
            var elapsed = (d["kMRMediaRemoteNowPlayingInfoElapsedTime"] as? Double) ?? 0.0
            let rate = (d["kMRMediaRemoteNowPlayingInfoPlaybackRate"] as? Double) ?? 0.0
            let isPlaying = playingFlag || rate > 0.01

            if isPlaying, let ts = d["kMRMediaRemoteNowPlayingInfoTimestamp"] as? Date {
                let delta = Date().timeIntervalSince(ts)
                if delta > 0 && delta < 86400 {
                    elapsed += delta * (rate > 0 ? rate : 1.0)
                }
            }
            if duration > 0 && elapsed > duration {
                elapsed = duration
            }

            var appName = "Media"
            if pidVal > 0, let running = NSRunningApplication(processIdentifier: pidVal), let name = running.localizedName {
                appName = name
            }

            let artId = (d["kMRMediaRemoteNowPlayingInfoArtworkIdentifier"] as? String) ?? "\(title)|\(artist)"
            if artId != lastArtId {
                lastArtId = artId
                if let artData = d["kMRMediaRemoteNowPlayingInfoArtworkData"] as? Data,
                   !artData.isEmpty,
                   artData.count < 512_000
                {
                    let mime = (d["kMRMediaRemoteNowPlayingInfoArtworkMIMEType"] as? String) ?? "image/jpeg"
                    cachedArtDataUrl = "data:\(mime);base64,\(artData.base64EncodedString())"
                } else {
                    cachedArtDataUrl = nil
                }
            }

            var obj: [String: Any] = [
                "app": appName,
                "title": title,
                "artist": artist,
                "album": album,
                "is_playing": isPlaying,
                "position_secs": elapsed,
                "duration_secs": duration,
            ]
            if let art = cachedArtDataUrl {
                obj["artwork_data_url"] = art
            }
            if let jsonData = try? JSONSerialization.data(withJSONObject: obj),
               let jsonStr = String(data: jsonData, encoding: .utf8)
            {
                print(jsonStr)
                fflush(stdout)
            }
        }

        // Read commands on stdin; exit cleanly when parent closes pipe
        DispatchQueue.global(qos: .userInteractive).async {
            while let line = readLine() {
                let cmd = line.trimmingCharacters(in: .whitespacesAndNewlines)
                switch cmd {
                case "play":
                    _ = sendCmd(0, nil)
                case "pause":
                    _ = sendCmd(1, nil)
                case "toggle", "play_pause":
                    _ = sendCmd(2, nil)
                case "next":
                    _ = sendCmd(4, nil)
                case "previous", "prev":
                    _ = sendCmd(5, nil)
                case "refresh":
                    break
                case "quit":
                    exit(0)
                default:
                    continue
                }
                usleep(120_000)
                emitSnapshot()
            }
            exit(0)
        }

        emitSnapshot()
        while true {
            usleep(1_000_000)
            emitSnapshot()
        }
    }

    // MARK: - On-Device Apple Vision OCR

    static func runVisionOCR(imagePath: String, languagesCSV: String) {
        let url = URL(fileURLWithPath: imagePath)
        guard let image = NSImage(contentsOf: url),
              let cgImage = image.cgImage(forProposedRect: nil, context: nil, hints: nil)
        else {
            fputs("Failed to load image\n", stderr)
            exit(2)
        }
        let request = VNRecognizeTextRequest()
        request.recognitionLevel = .accurate
        request.usesLanguageCorrection = true
        if !languagesCSV.isEmpty {
            request.recognitionLanguages = languagesCSV.split(separator: ",").map(String.init)
        }
        let handler = VNImageRequestHandler(cgImage: cgImage, options: [:])
        do {
            try handler.perform([request])
            let lines = (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }
            print(lines.joined(separator: "\n"))
            exit(0)
        } catch {
            fputs("\(error)\n", stderr)
            exit(3)
        }
    }

    // MARK: - Native NSColorSampler Screen Eyedropper

    static func runColorPicker() {
        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        let sampler = NSColorSampler()
        sampler.show { selected in
            if let c = selected?.usingColorSpace(.sRGB) {
                let r = Int(round(c.redComponent * 255))
                let g = Int(round(c.greenComponent * 255))
                let b = Int(round(c.blueComponent * 255))
                print(String(format: "#%02X%02X%02X", r, g, b))
                exit(0)
            } else {
                exit(1)
            }
        }
        RunLoop.main.run()
    }
}
