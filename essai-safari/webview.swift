// TEMPORAIRE (branche essai-safari) : ouvre l'interface de Penderie (fausses
// données) dans une WKWebView, le moteur de la vraie app, comme Tauri le fait
// (adresse tauri://localhost, fenêtre de 1200 x 780 centrée), et écrit le style
// d'un bouton nu et la taille des photos des cartes.
//     swiftc -parse-as-library essai-safari/webview.swift -o webview
//     ./webview <dossier des pages> <page>...
import AppKit
import WebKit

/// Mesures faites dans chaque page, renvoyées au programme par le canal « essai ».
let measure = """
(async () => {
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  for (let i = 0; i < 100 && document.querySelectorAll(".grid .photo").length < 6; i++) await wait(100);
  await wait(1500);
  const size = (e) => { const b = e.getBoundingClientRect(); return Math.round(b.width) + " x " + Math.round(b.height); };
  const bare = document.createElement("button");
  document.body.append(bare);
  const card = document.querySelector(".grid .card");
  const result = {
    fenetre: innerWidth + " x " + innerHeight,
    bouton_nu: getComputedStyle(bare).alignItems,
    carte: card ? getComputedStyle(card).alignItems : null,
    photos_des_cartes: [...document.querySelectorAll(".grid .photo")].slice(0, 3).map(size),
    erreurs: window.__errors || [],
  };
  bare.remove();
  window.webkit.messageHandlers.essai.postMessage(JSON.stringify(result));
})();
"""

/// Sert les fichiers des pages d'essai à l'adresse tauri://localhost/…
@MainActor
final class Pages: NSObject, WKURLSchemeHandler {
    let root: URL

    init(root: URL) {
        self.root = root
    }

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        guard let url = task.request.url else { return }
        let file = root.appendingPathComponent(url.path)
        guard let data = try? Data(contentsOf: file) else {
            task.didFailWithError(URLError(.fileDoesNotExist))
            return
        }
        let types = [
            "html": "text/html", "js": "text/javascript", "css": "text/css",
            "png": "image/png", "svg": "image/svg+xml", "woff2": "font/woff2",
        ]
        let response = HTTPURLResponse(
            url: url, statusCode: 200, httpVersion: "HTTP/1.1",
            headerFields: ["Content-Type": types[file.pathExtension] ?? "application/octet-stream"])!
        task.didReceive(response)
        task.didReceive(data)
        task.didFinish()
    }

    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {}
}

@MainActor
final class Test: NSObject, NSApplicationDelegate, WKScriptMessageHandler {
    let pages: Pages
    var queue: [String]
    var current = ""
    var window: NSWindow?
    var webView: WKWebView?

    init(root: URL, queue: [String]) {
        pages = Pages(root: root)
        self.queue = queue
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        let bundle = Bundle(for: WKWebView.self)
        let short = bundle.infoDictionary?["CFBundleShortVersionString"] ?? "?"
        let version = bundle.infoDictionary?["CFBundleVersion"] ?? "?"
        print("WebKit de la WKWebView : \(short) (\(version)), \(bundle.bundlePath)")

        let config = WKWebViewConfiguration()
        config.setURLSchemeHandler(pages, forURLScheme: "tauri")
        config.userContentController.add(self, name: "essai")
        config.userContentController.addUserScript(
            WKUserScript(source: measure, injectionTime: .atDocumentEnd, forMainFrameOnly: true))

        // Comme Tauri : contenu de 1200 x 780, fenêtre centrée sur l'écran.
        let frame = NSRect(x: 0, y: 0, width: 1200, height: 780)
        let window = NSWindow(
            contentRect: frame, styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered, defer: false)
        let webView = WKWebView(frame: frame, configuration: config)
        webView.autoresizingMask = [.width, .height]
        window.contentView?.addSubview(webView)
        window.center()
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        self.window = window
        self.webView = webView

        // Garde-fou : jamais plus de deux minutes.
        DispatchQueue.main.asyncAfter(deadline: .now() + 120) {
            print("Trop long : arrêt.")
            exit(2)
        }
        next()
    }

    func next() {
        guard !queue.isEmpty else {
            NSApp.terminate(nil)
            return
        }
        current = queue.removeFirst()
        webView?.load(URLRequest(url: URL(string: "tauri://localhost/" + current)!))
    }

    func userContentController(
        _ userContentController: WKUserContentController, didReceive message: WKScriptMessage
    ) {
        print("\(current) : \(message.body)")
        next()
    }
}

@main
enum Main {
    @MainActor
    static func main() {
        // Une ligne écrite = une ligne envoyée (sinon tout arrive à la fin, ou rien en cas d'arrêt).
        setvbuf(stdout, nil, _IOLBF, 0)
        let arguments = CommandLine.arguments
        guard arguments.count >= 3 else {
            print("Usage : webview <dossier des pages> <page>...")
            exit(1)
        }
        let test = Test(root: URL(fileURLWithPath: arguments[1]), queue: Array(arguments.dropFirst(2)))
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        app.delegate = test
        // Le délégué n'est qu'une référence faible : garder « test » en vie pendant toute l'exécution.
        withExtendedLifetime(test) {
            app.run()
        }
    }
}
