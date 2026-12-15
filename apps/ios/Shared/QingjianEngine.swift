import Foundation
import QingjianCoreFFI

struct CloudConfiguration: Encodable, Sendable {
    var baseURL: String
    var model: String
    var apiKey: String
    var predict: Bool
    var timeoutMS: UInt64 = 10_000

    enum CodingKeys: String, CodingKey {
        case baseURL = "base_url"
        case model
        case apiKey = "api_key"
        case predict
        case timeoutMS = "timeout_ms"
    }
}

final class QingjianEngine: @unchecked Sendable {
    private var handle: OpaquePointer?

    init(
        dataDirectory: URL,
        userDirectory: URL,
        cloud: CloudConfiguration? = nil,
        input: InputPreferences = .current
    ) throws {
        handle = dataDirectory.path.withCString { dataPath in
            userDirectory.path.withCString { userPath in qj_engine_create(dataPath, userPath) }
        }
        guard handle != nil else { throw EngineError.initializationFailed }
        _ = apply(input)
        if let cloud {
            let json = try JSONEncoder().encode(cloud)
            let value = String(decoding: json, as: UTF8.self)
            _ = value.withCString { qj_session_set_cloud(handle, $0) }
        }
    }

    deinit {
        qj_engine_destroy(handle)
    }

    func push(_ character: Character) -> InputFrame {
        guard let scalar = character.unicodeScalars.first else { return .empty }
        return decode(qj_session_push(handle, scalar.value))
    }

    func backspace(isRepeat: Bool = false) -> InputFrame {
        decode(qj_session_backspace(handle, isRepeat))
    }

    func select(_ index: Int) -> InputFrame {
        decode(qj_session_select(handle, index))
    }

    func space() -> InputFrame { decode(qj_session_space(handle)) }
    func commitRaw() -> InputFrame { decode(qj_session_commit_raw(handle)) }
    func clear() -> InputFrame { decode(qj_session_clear(handle)) }

    func setEnglish(_ enabled: Bool) -> InputFrame {
        decode(qj_session_set_english_mode(handle, enabled))
    }

    func setNineKey(_ enabled: Bool) -> InputFrame {
        decode(qj_session_set_nine_key(handle, enabled, false))
    }

    func setPrivate(_ enabled: Bool) {
        qj_session_set_private(handle, enabled)
    }

    func setSurrounding(before: String, after: String) {
        before.withCString { beforeText in
            after.withCString { afterText in
                qj_session_set_surrounding(handle, beforeText, afterText)
            }
        }
    }

    func translate(_ text: String, source: String = "zh", target: String = "en") -> Bool {
        text.withCString { value in
            source.withCString { sourceCode in
                target.withCString { targetCode in
                    qj_session_translate_between(handle, value, sourceCode, targetCode)
                }
            }
        }
    }

    func pollTranslation() -> String? {
        guard let pointer = qj_session_poll_translation(handle) else { return nil }
        defer { qj_string_free(pointer) }
        return try? JSONDecoder().decode(String?.self, from: Data(String(cString: pointer).utf8))
    }

    func pollPrediction() -> InputFrame? {
        guard let pointer = qj_session_poll_prediction(handle) else { return nil }
        defer { qj_string_free(pointer) }
        let value = String(cString: pointer)
        guard !value.isEmpty else { return nil }
        return try? JSONDecoder().decode(InputFrame.self, from: Data(value.utf8))
    }

    func cancelTranslation() {
        qj_session_cancel_translation(handle)
    }

    func apply(_ input: InputPreferences) -> InputFrame {
        _ = decode(qj_session_set_nine_key(handle, false, false))
        _ = decode(qj_session_set_zhuyin(handle, false))
        _ = decode(qj_session_set_wubi(handle, false, false, true))
        _ = "".withCString { scheme in
            decode(qj_session_set_shuangpin(handle, scheme, false))
        }
        var result = decode(qj_session_set_traditional(handle, input.traditional))
        switch input.scheme {
        case .nineKey:
            result = decode(qj_session_set_nine_key(handle, true, false))
        case .shuangpin:
            result = input.shuangpin.withCString { scheme in
                decode(qj_session_set_shuangpin(handle, scheme, false))
            }
        case .zhuyin:
            result = decode(qj_session_set_zhuyin(handle, true))
        case .wubi:
            result = decode(qj_session_set_wubi(handle, true, false, true))
        case .fullPinyin:
            break
        }
        return result
    }

    func flush() { qj_session_flush(handle) }

    private func decode(_ pointer: UnsafeMutablePointer<CChar>?) -> InputFrame {
        guard let pointer else { return .empty }
        defer { qj_string_free(pointer) }
        let data = Data(String(cString: pointer).utf8)
        return (try? JSONDecoder().decode(InputFrame.self, from: data)) ?? .empty
    }

    enum EngineError: LocalizedError {
        case initializationFailed
        var errorDescription: String? {
            switch self {
            case .initializationFailed: "青简 Rust 引擎初始化失败。请检查词库文件。"
            }
        }
    }
}

struct CatalogSection: Decodable, Sendable, Identifiable {
    let group: String
    let name: String
    let items: [String]
    var id: String { "\(group)-\(name)" }
}

enum CoreCatalog {
    static func sections() -> [CatalogSection] {
        guard let pointer = qj_store_catalog() else { return [] }
        defer { qj_string_free(pointer) }
        return (try? JSONDecoder().decode([CatalogSection].self, from: Data(String(cString: pointer).utf8))) ?? []
    }
}

enum InputScheme: String, CaseIterable, Identifiable, Sendable {
    case fullPinyin
    case nineKey
    case shuangpin
    case zhuyin
    case wubi

    var id: String { rawValue }
    var title: String {
        switch self {
        case .fullPinyin: "全拼"
        case .nineKey: "九宫格"
        case .shuangpin: "双拼"
        case .zhuyin: "大千注音"
        case .wubi: "五笔 86"
        }
    }
}

struct InputPreferences: Equatable, Sendable {
    var scheme: InputScheme
    var shuangpin: String
    var traditional: Bool

    static var current: InputPreferences {
        let defaults = UserDefaults(suiteName: QingjianPaths.appGroup)
        return InputPreferences(
            scheme: InputScheme(rawValue: defaults?.string(forKey: "input.scheme") ?? "fullPinyin") ?? .fullPinyin,
            shuangpin: defaults?.string(forKey: "input.shuangpin") ?? "xiaohe",
            traditional: defaults?.bool(forKey: "input.traditional") ?? false
        )
    }
}

@MainActor
enum AISettings {
    private static let defaults = UserDefaults(suiteName: QingjianPaths.appGroup)

    static var baseURL: String {
        get { defaults?.string(forKey: "ai.baseURL") ?? "https://api.openai.com/v1" }
        set { defaults?.set(newValue, forKey: "ai.baseURL") }
    }

    static var model: String {
        get { defaults?.string(forKey: "ai.model") ?? "gpt-4o-mini" }
        set { defaults?.set(newValue, forKey: "ai.model") }
    }

    static var predictionEnabled: Bool {
        get { defaults?.bool(forKey: "ai.predictionEnabled") ?? false }
        set { defaults?.set(newValue, forKey: "ai.predictionEnabled") }
    }

    static var timeoutSeconds: Double {
        get { defaults?.double(forKey: "ai.timeoutSeconds").nonzero ?? 10 }
        set { defaults?.set(newValue, forKey: "ai.timeoutSeconds") }
    }

    static func configuration() -> CloudConfiguration? {
        guard let key = KeychainStore.loadAPIKey(), !key.isEmpty else { return nil }
        return CloudConfiguration(
            baseURL: baseURL,
            model: model,
            apiKey: key,
            predict: predictionEnabled,
            timeoutMS: UInt64(timeoutSeconds * 1_000)
        )
    }
}

private extension Double {
    var nonzero: Double? { self == 0 ? nil : self }
}
