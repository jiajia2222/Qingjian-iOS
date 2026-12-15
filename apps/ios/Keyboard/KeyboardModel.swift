import Observation
import AudioToolbox
import UIKit
import QingjianCoreFFI

@MainActor
@Observable
final class KeyboardModel {
    private(set) var frame = InputFrame.empty
    private(set) var status = "正在加载青简本地引擎…"
    private(set) var isReady = false
    private(set) var isEnglish = false
    private(set) var isShifted = false
    private(set) var activePanel: String?
    private(set) var catalog: [CatalogSection] = []
    weak var controller: UIInputViewController?

    private var engine: QingjianEngine?
    private var userDirectory: URL?
    private var repeatTask: Task<Void, Never>?
    private var predictionTask: Task<Void, Never>?
    private var appliedInput = InputPreferences.current

    init(controller: UIInputViewController) {
        self.controller = controller
        Task { await loadEngine() }
    }

    var needsInputModeSwitchKey: Bool {
        controller?.needsInputModeSwitchKey ?? false
    }

    func loadEngine() async {
        let cloud = AISettings.configuration()
        let result = await Task.detached(priority: .userInitiated) { () -> (QingjianEngine?, URL?, InputPreferences, String?) in
            do {
                let root = try QingjianPaths.sharedRoot()
                let data = root.appending(path: "Data", directoryHint: .isDirectory)
                let user = try QingjianPaths.userDirectory()
                guard FileManager.default.fileExists(atPath: data.appending(path: "dict.qj").path) else {
                    throw QingjianPaths.PathError.dictionaryMissing
                }
                let input = InputPreferences.current
                let engine = try QingjianEngine(
                    dataDirectory: data,
                    userDirectory: user,
                    cloud: cloud,
                    input: input
                )
                return (engine, user, input, nil)
            } catch {
                return (nil, nil, .current, error.localizedDescription)
            }
        }.value

        engine = result.0
        userDirectory = result.1
        appliedInput = result.2
        if let engine = result.0 {
            isReady = true
            status = "青简本地引擎已就绪"
            catalog = CoreCatalog.sections()
            handle(engine.commitRaw())
            refreshContext()
        } else {
            status = result.3 ?? "无法加载本地引擎"
        }
    }

    func type(_ text: String) {
        applyInputChanges()
        guard isReady, let engine else {
            controller?.textDocumentProxy.insertText(text)
            return
        }
        let value = isEnglish && isShifted ? text.uppercased() : text.lowercased()
        guard let character = value.first else { return }
        haptic()
        handle(engine.push(character))
        if isEnglish && isShifted { isShifted = false }
    }

    func selectCandidate(_ index: Int) {
        applyInputChanges()
        guard let engine else { return }
        haptic()
        handle(engine.select(index))
        refreshContext()
    }

    func space() {
        applyInputChanges()
        guard let engine else {
            controller?.textDocumentProxy.insertText(" ")
            return
        }
        haptic()
        handle(engine.space())
        refreshContext()
    }

    func punctuation(_ text: String) {
        applyInputChanges()
        if let engine, !frame.preedit.isEmpty { handle(engine.commitRaw()) }
        haptic()
        controller?.textDocumentProxy.insertText(text)
        refreshContext()
    }

    func backspace(isRepeat: Bool = false) {
        applyInputChanges()
        guard let engine else {
            controller?.textDocumentProxy.deleteBackward()
            return
        }
        haptic()
        handle(engine.backspace(isRepeat: isRepeat))
        refreshContext()
    }

    func setBackspaceHeld(_ held: Bool) {
        repeatTask?.cancel()
        repeatTask = nil
        guard held else { return }
        repeatTask = Task {
            try? await Task.sleep(for: .milliseconds(450))
            guard !Task.isCancelled else { return }
            while !Task.isCancelled {
                backspace(isRepeat: true)
                try? await Task.sleep(for: .milliseconds(72))
            }
        }
    }

    func toggleEnglish() {
        applyInputChanges()
        guard let engine else { return }
        isEnglish.toggle()
        handle(engine.setEnglish(isEnglish))
    }

    func toggleShift() {
        isShifted.toggle()
    }

    func togglePanel(_ panel: String) {
        activePanel = activePanel == panel ? nil : panel
    }

    func insertCatalogItem(_ text: String) {
        if let engine, !frame.preedit.isEmpty { handle(engine.commitRaw()) }
        controller?.textDocumentProxy.insertText(text)
        if let userDirectory {
            userDirectory.path.withCString { directory in
                text.withCString { item in qj_store_catalog_record_use(directory, item) }
            }
        }
        activePanel = nil
        refreshContext()
    }

    func moveCursor(by offset: Int) {
        guard frame.preedit.isEmpty, offset != 0 else { return }
        controller?.textDocumentProxy.adjustTextPosition(byCharacterOffset: offset)
        refreshContext()
    }

    func refreshContext() {
        guard let engine, let proxy = controller?.textDocumentProxy else { return }
        let isPrivate = proxy.isSecureTextEntry ?? true
        engine.setPrivate(isPrivate)
        guard !isPrivate else { return }
        engine.setSurrounding(
            before: String((proxy.documentContextBeforeInput ?? "").suffix(64)),
            after: String((proxy.documentContextAfterInput ?? "").prefix(32))
        )
        schedulePredictionPolling()
    }

    func flush() {
        setBackspaceHeld(false)
        engine?.flush()
    }

    private func handle(_ next: InputFrame) {
        guard let proxy = controller?.textDocumentProxy else {
            frame = next
            return
        }
        if next.replace > 0 {
            for _ in 0..<min(next.replace, 256) { proxy.deleteBackward() }
        }
        if !next.commit.isEmpty { proxy.insertText(next.commit) }
        frame = next
        schedulePredictionPolling()
    }

    private func applyInputChanges() {
        let current = InputPreferences.current
        guard current != appliedInput, let engine else { return }
        appliedInput = current
        handle(engine.apply(current))
    }

    private func schedulePredictionPolling() {
        predictionTask?.cancel()
        guard isReady, !frame.preedit.isEmpty, let engine else { return }
        predictionTask = Task {
            for _ in 0..<24 {
                try? await Task.sleep(for: .milliseconds(100))
                guard !Task.isCancelled else { return }
                if let prediction = engine.pollPrediction() {
                    handle(prediction)
                    return
                }
            }
        }
    }

    private func haptic() {
        let enabled = UserDefaults(suiteName: QingjianPaths.appGroup)?.object(forKey: "keyboard.haptics") as? Bool ?? true
        if enabled { UIImpactFeedbackGenerator(style: .soft).impactOccurred(intensity: 0.65) }
        let sound = UserDefaults(suiteName: QingjianPaths.appGroup)?.bool(forKey: "keyboard.sound") ?? false
        if sound { AudioServicesPlaySystemSound(1104) }
    }
}
