import Darwin
import Foundation
import QingjianCoreFFI

@MainActor
final class QingjianBonjourDiscovery: NSObject, @preconcurrency NetServiceBrowserDelegate, @preconcurrency NetServiceDelegate {
    private static let serviceType = "_qjclip._tcp."
    private let browser = NetServiceBrowser()
    private var ownService: NetService?
    private var discovered: [String: NetService] = [:]
    private var resolvedIDs: [String: String] = [:]
    private var ownID: String?
    private var onIssue: (@MainActor (String) -> Void)?

    override init() {
        super.init()
        browser.delegate = self
    }

    func start(deviceID: String, port: UInt16, name: String, model: String = "iOS", onIssue: @escaping @MainActor (String) -> Void) {
        stop()
        ownID = deviceID
        self.onIssue = onIssue

        let instance = "qj-\(deviceID.prefix(32))"
        let service = NetService(domain: "local.", type: Self.serviceType, name: instance, port: Int32(port))
        service.delegate = self
        service.setTXTRecord(NetService.data(fromTXTRecord: [
            "id": Data(deviceID.utf8),
            "name": Data(name.utf8),
            "model": Data(model.utf8),
            "v": Data("1".utf8),
        ]))
        ownService = service
        service.publish()

        browser.searchForServices(ofType: Self.serviceType, inDomain: "local.")
    }

    func stop() {
        browser.stop()
        ownService?.stop()
        ownService = nil
        for service in discovered.values { service.stop() }
        discovered.removeAll()
        for deviceID in resolvedIDs.values {
            deviceID.withCString { qj_clipboard_sync_gone($0) }
        }
        resolvedIDs.removeAll()
        ownID = nil
        onIssue = nil
    }

    func netServiceBrowser(_ browser: NetServiceBrowser, didFind service: NetService, moreComing: Bool) {
        let serviceKey = key(for: service)
        guard discovered[serviceKey] == nil else { return }
        discovered[serviceKey] = service
        service.delegate = self
        service.resolve(withTimeout: 5)
    }

    func netServiceBrowser(_ browser: NetServiceBrowser, didRemove service: NetService, moreComing: Bool) {
        let serviceKey = key(for: service)
        discovered.removeValue(forKey: serviceKey)?.stop()
        if let deviceID = resolvedIDs.removeValue(forKey: serviceKey) {
            deviceID.withCString { qj_clipboard_sync_gone($0) }
        }
    }

    func netServiceBrowser(_ browser: NetServiceBrowser, didNotSearch errorDict: [String: NSNumber]) {
        onIssue?("Bonjour 局域网发现失败。请检查系统本地网络权限；手动地址配对也需要系统允许局域网连接。")
    }

    func netServiceDidResolveAddress(_ sender: NetService) {
        let serviceKey = key(for: sender)
        let record = sender.txtRecordData().map(NetService.dictionary(fromTXTRecord:)) ?? [:]
        guard let deviceID = record["id"].flatMap({ String(data: $0, encoding: .utf8) }),
              record["v"].flatMap({ String(data: $0, encoding: .utf8) }) == "1",
              deviceID != ownID,
              let name = record["name"].flatMap({ String(data: $0, encoding: .utf8) }),
              let model = record["model"].flatMap({ String(data: $0, encoding: .utf8) }),
              let address = sender.addresses?.compactMap({ numericAddress($0, port: sender.port) }).first(where: { $0.family == AF_INET })
                  ?? sender.addresses?.compactMap({ numericAddress($0, port: sender.port) }).first(where: { $0.family == AF_INET6 && $0.scopeID == 0 }) else {
            return
        }
        resolvedIDs[serviceKey] = deviceID
        deviceID.withCString { id in
            name.withCString { deviceName in
                model.withCString { deviceModel in
                    address.value.withCString { socketAddress in
                        qj_clipboard_sync_found(id, deviceName, deviceModel, socketAddress)
                    }
                }
            }
        }
    }

    func netService(_ sender: NetService, didNotResolve errorDict: [String: NSNumber]) {
        discovered.removeValue(forKey: key(for: sender))
    }

    func netServiceDidNotPublish(_ sender: NetService, didNotPublish errorDict: [String: NSNumber]) {
        onIssue?("Bonjour 广播失败。请检查系统本地网络权限；手动地址配对也需要系统允许局域网连接。")
    }

    private func key(for service: NetService) -> String {
        "\(service.domain)|\(service.type)|\(service.name)"
    }

    private func numericAddress(_ data: Data, port: Int) -> (value: String, family: Int32, scopeID: UInt32)? {
        data.withUnsafeBytes { bytes in
            guard let base = bytes.baseAddress else { return nil }
            let address = base.assumingMemoryBound(to: sockaddr.self)
            var host = [CChar](repeating: 0, count: Int(NI_MAXHOST))
            let status = host.withUnsafeMutableBufferPointer { buffer in
                getnameinfo(
                    address,
                    socklen_t(data.count),
                    buffer.baseAddress,
                    socklen_t(buffer.count),
                    nil,
                    0,
                    NI_NUMERICHOST
                )
            }
            guard status == 0 else { return nil }
            let family = Int32(address.pointee.sa_family)
            let scopeID = family == AF_INET6
                ? base.assumingMemoryBound(to: sockaddr_in6.self).pointee.sin6_scope_id
                : 0
            let hostText = String(cString: host)
            let socketAddress = family == AF_INET6
                ? "[\(hostText)]:\(port)"
                : "\(hostText):\(port)"
            return (socketAddress, family, scopeID)
        }
    }
}
