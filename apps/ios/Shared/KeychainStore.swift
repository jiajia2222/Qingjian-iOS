import Foundation
import Security

enum KeychainStore {
    private static let service = "org.qingjian.ios.port.ai"
    private static let apiAccount = "openai-compatible-api-key"
    private static let relayAccount = "clipboard-relay-token"

    static func loadAPIKey() -> String? {
        load(account: apiAccount)
    }

    static func saveAPIKey(_ key: String) throws {
        try save(key, account: apiAccount)
    }

    static func deleteAPIKey() throws {
        try delete(account: apiAccount)
    }

    static func loadRelayToken() -> String? {
        load(account: relayAccount)
    }

    static func saveRelayToken(_ token: String) throws {
        try save(token, account: relayAccount)
    }

    static func deleteRelayToken() throws {
        try delete(account: relayAccount)
    }

    private static func load(account: String) -> String? {
        var query = baseQuery(account: account)
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne
        var result: CFTypeRef?
        guard SecItemCopyMatching(query as CFDictionary, &result) == errSecSuccess,
              let data = result as? Data else {
            return nil
        }
        return String(data: data, encoding: .utf8)
    }

    private static func save(_ value: String, account: String) throws {
        let data = Data(value.utf8)
        let query = baseQuery(account: account)
        let update = [kSecValueData as String: data]
        let status = SecItemUpdate(query as CFDictionary, update as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw KeychainError(status: status)
        }
        if status == errSecItemNotFound {
            var insert = query
            insert[kSecValueData as String] = data
            insert[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            let addStatus = SecItemAdd(insert as CFDictionary, nil)
            guard addStatus == errSecSuccess else { throw KeychainError(status: addStatus) }
        }
    }

    private static func delete(account: String) throws {
        let status = SecItemDelete(baseQuery(account: account) as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw KeychainError(status: status)
        }
    }

    private static func baseQuery(account: String) -> [String: Any] {
        var query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        if let accessGroup = Bundle.main.object(forInfoDictionaryKey: "QJKeychainAccessGroup") as? String,
           !accessGroup.isEmpty {
            query[kSecAttrAccessGroup as String] = accessGroup
        }
        return query
    }

    struct KeychainError: LocalizedError {
        let status: OSStatus
        var errorDescription: String? {
            "Keychain 错误（\(status)）"
        }
    }
}
