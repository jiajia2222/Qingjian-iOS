import QingjianCoreFFI
import SwiftUI
import UIKit

@MainActor
struct ClipboardSyncView: View {
    @State private var bonjour = QingjianBonjourDiscovery()
    @Environment(\.scenePhase) private var scenePhase
    @AppStorage("clipboard.deviceName", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var deviceName = ""
    @AppStorage("clipboard.relayAddress", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var relayAddress = ""
    @State private var relayToken = KeychainStore.loadRelayToken() ?? ""
    @State private var localAddress = ""
    @State private var pairingCode = ""
    @State private var peerAddress = ""
    @State private var peerCode = ""
    @State private var relayTarget = ""
    @State private var relayPairCode = ""
    @State private var syncInfo: SyncInfo?
    @State private var inventory = SyncInventory(peers: [], nearby: [])
    @State private var history: [ClipboardHistoryItem] = []
    @State private var receivedText: String?
    @State private var status = "同步默认关闭。开启后只在应用处于前台时运行。"
    @State private var isRunning = false
    @State private var relayIsRunning = false
    @State private var busy = false

    var body: some View {
        Form {
            Section("前台局域网同步") {
                TextField("设备名称", text: $deviceName)
                Button(isRunning ? "停止同步" : "开启前台同步") {
                    if isRunning { stopSync() }
                    else { startSync() }
                }
                .disabled(busy)
                if let syncInfo {
                    LabeledContent("设备 ID", value: syncInfo.id)
                    LabeledContent("监听端口", value: "\(syncInfo.port)")
                }
                Text(status)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                Text("iOS 不允许输入法在后台持续运行。青简只在本应用打开期间发现设备和同步；剪贴板内容需要你点下面的“读取并同步”按钮，系统也可能显示粘贴提示。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section("配对设备") {
                Button(pairingCode.isEmpty ? "生成一次性配对码" : "配对码：\(pairingCode)") {
                    beginPairing()
                }
                .disabled(!isRunning)
                TextField("对方 IP:端口", text: $peerAddress)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                TextField("对方配对码", text: $peerCode)
                    .keyboardType(.numberPad)
                Button("通过局域网配对") { joinLocalPeer() }
                    .disabled(!isRunning || peerAddress.isEmpty || peerCode.isEmpty || busy)

                if !inventory.nearby.isEmpty {
                    ForEach(inventory.nearby) { device in
                        Button {
                            peerAddress = device.address
                        } label: {
                            VStack(alignment: .leading) {
                                Text(device.name)
                                Text("\(device.address) · \(device.model)")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                        }
                        .foregroundStyle(.primary)
                    }
                }
                ForEach(inventory.peers) { peer in
                    HStack {
                        VStack(alignment: .leading) {
                            Text(peer.name)
                            Text("\(peer.status) · \(peer.id)")
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        Button("解绑", role: .destructive) { unpair(peer.id) }
                    }
                }
            }

            Section("自建中继") {
                TextField("中继 IPv4:端口或 [IPv6]:端口", text: $relayAddress)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                SecureField("中继令牌（可选）", text: $relayToken)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                Button("保存中继配置") { saveRelaySettings() }
                Button(relayIsRunning ? "停止中继接入" : "开启中继接入") {
                    if relayIsRunning { stopRelay() }
                    else { startRelay() }
                }
                .disabled(!isRunning || relayAddress.isEmpty || busy)
                TextField("对方设备 ID", text: $relayTarget)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                TextField("一次性配对码", text: $relayPairCode)
                    .keyboardType(.numberPad)
                HStack {
                    Button("经中继配对") { joinRelayPeer() }
                    Button("经中继同步") { syncRelayPeer() }
                }
                .disabled(!isRunning || relayAddress.isEmpty || relayTarget.isEmpty || busy)
                Text("中继只转发加密字节流，协议握手与端到端加密由青简官方同步核心负责。连接只在应用前台运行。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section("剪贴板历史") {
                Button("读取并同步当前剪贴板") { capturePasteboard() }
                    .disabled(!isRunning)
                if let receivedText {
                    Text("收到：\(receivedText)")
                        .font(.footnote)
                        .textSelection(.enabled)
                    Button("复制收到的文字") {
                        UIPasteboard.general.string = receivedText
                    }
                }
                ForEach(Array(history.enumerated()), id: \.offset) { _, item in
                    Button {
                        if let imagePath = item.image,
                           let image = UIImage(contentsOfFile: imagePath) {
                            UIPasteboard.general.image = image
                            status = "图片已复制到系统剪贴板。"
                        } else if !item.text.isEmpty {
                            UIPasteboard.general.string = item.text
                            status = "文字已复制到系统剪贴板。"
                        }
                    } label: {
                        HStack {
                            if let imagePath = item.image,
                               let image = UIImage(contentsOfFile: imagePath) {
                                Image(uiImage: image)
                                    .resizable()
                                    .scaledToFit()
                                    .frame(maxWidth: 88, maxHeight: 68)
                                Text(item.text.isEmpty ? "图片 · 点击复制" : item.text)
                                    .lineLimit(2)
                            } else {
                                Text(item.text.isEmpty ? "无法读取图片" : item.text)
                                    .lineLimit(2)
                            }
                        }
                    }
                    .foregroundStyle(.primary)
                }
            }
        }
        .task { await refreshWhileVisible() }
        .onChange(of: scenePhase) { _, phase in
            if phase != .active { stopAll() }
        }
    }

    private func startSync() {
        busy = true
        let requestedName = deviceName
        Task {
            let result = await Task.detached(priority: .userInitiated) { () -> (Bool, String, SyncInfo?) in
                do {
                    let user = try QingjianPaths.userDirectory()
                    let name = requestedName.isEmpty
                        ? (ClipboardBridge.defaultName(userDirectory: user.path) ?? "iPhone")
                        : requestedName
                    let started = ClipboardBridge.start(userDirectory: user.path, name: name)
                    return (started, name, started ? ClipboardBridge.info() : nil)
                } catch {
                    return (false, error.localizedDescription, nil)
                }
            }.value
            busy = false
            isRunning = result.0
            if deviceName.isEmpty { deviceName = result.1 }
            syncInfo = result.2
            status = result.0 ? "已开启。切到后台或锁屏时同步会停止。" : "启动失败：\(result.1)"
            if let info = result.2 {
                bonjour.start(deviceID: info.id, port: info.port, name: result.1) { message in
                    status = message
                }
            }
            if isRunning { await refreshDevicesAndHistory() }
        }
    }

    private func stopSync() {
        bonjour.stop()
        isRunning = false
        relayIsRunning = false
        syncInfo = nil
        Task {
            await Task.detached(priority: .utility) { qj_clipboard_relay_stop() }.value
            await Task.detached(priority: .utility) { qj_clipboard_sync_stop() }.value
        }
        status = "同步已停止。"
    }

    private func stopRelay() {
        relayIsRunning = false
        Task.detached(priority: .utility) { qj_clipboard_relay_stop() }
    }

    private func stopAll() {
        if isRunning { stopSync() }
        else { stopRelay() }
    }

    private func beginPairing() {
        pairingCode = ClipboardBridge.beginPairing() ?? ""
        status = pairingCode.isEmpty ? "无法生成配对码。" : "配对码一次有效；请在对方设备上输入设备地址与此码。"
    }

    private func joinLocalPeer() {
        busy = true
        let address = peerAddress
        let code = peerCode
        Task {
            let joined = await Task.detached(priority: .userInitiated) {
                ClipboardBridge.join(address: address, code: code)
            }.value
            busy = false
            status = joined ? "配对请求已提交，等待核心握手结果。" : "无法连接该设备，请检查地址与配对码。"
            await refreshDevicesAndHistory()
        }
    }

    private func startRelay() {
        busy = true
        let address = relayAddress
        let token = relayToken
        Task {
            let started = await Task.detached(priority: .userInitiated) {
                ClipboardBridge.startRelay(address: address, token: token)
            }.value
            relayIsRunning = started
            busy = false
            status = started ? "已连接中继；后台运行仍受 iOS 限制。" : "无法连接中继服务器。"
        }
    }

    private func saveRelaySettings() {
        do {
            if relayToken.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                try KeychainStore.deleteRelayToken()
            } else {
                try KeychainStore.saveRelayToken(relayToken)
            }
            status = "中继配置已保存，令牌保存在 Keychain。"
        } catch {
            status = error.localizedDescription
        }
    }

    private func joinRelayPeer() {
        busy = true
        let address = relayAddress
        let token = relayToken
        let target = relayTarget
        let code = relayPairCode
        Task {
            let result = await Task.detached(priority: .userInitiated) {
                ClipboardBridge.joinRelay(address: address, token: token, target: target, code: code)
            }.value
            busy = false
            status = result ? "中继配对请求已提交。" : "中继配对失败。"
        }
    }

    private func syncRelayPeer() {
        busy = true
        let address = relayAddress
        let token = relayToken
        let target = relayTarget
        Task {
            let result = await Task.detached(priority: .userInitiated) {
                ClipboardBridge.syncRelay(address: address, token: token, target: target)
            }.value
            busy = false
            status = result ? "中继同步请求已提交。" : "中继同步失败。"
        }
    }

    private func unpair(_ deviceID: String) {
        deviceID.withCString { qj_clipboard_sync_unpair($0) }
        Task { await refreshDevicesAndHistory() }
    }

    private func capturePasteboard() {
        let pasteboard = UIPasteboard.general
        let userPath = (try? QingjianPaths.userDirectory().path) ?? ""
        guard !userPath.isEmpty else {
            status = "共享存储不可用。"
            return
        }
        if let image = pasteboard.image, let data = image.pngData() {
            ClipboardBridge.addImage(data, userDirectory: userPath)
            status = "图片已加入本地历史并通知同步服务。"
        } else if let text = pasteboard.string, !text.isEmpty {
            ClipboardBridge.addText(text, userDirectory: userPath)
            status = "文字已加入本地历史并通知同步服务。"
        } else {
            status = "当前剪贴板没有可同步的文字或图片。"
        }
        Task { await refreshDevicesAndHistory() }
    }

    private func refreshWhileVisible() async {
        if let info = await Task.detached(priority: .utility, operation: ClipboardBridge.info).value {
            syncInfo = info
            isRunning = true
        }
        while !Task.isCancelled {
            if isRunning {
                if let event = await Task.detached(priority: .utility, operation: ClipboardBridge.poll).value {
                    if event.type == "finished", let text = event.text { receivedText = text }
                    status = event.statusText
                }
                await refreshDevicesAndHistory()
            }
            try? await Task.sleep(for: .milliseconds(500))
        }
    }

    private func refreshDevicesAndHistory() async {
        let result = await Task.detached(priority: .utility) {
            let devices = ClipboardBridge.devices()
            let history = (try? QingjianPaths.userDirectory()).map { directory in
                ClipboardBridge.history(userDirectory: directory.path)
            } ?? []
            return (devices, history)
        }.value
        inventory = result.0
        history = result.1
    }
}

private enum ClipboardBridge {
    static func defaultName(userDirectory: String) -> String? {
        userDirectory.withCString { path in
            guard let pointer = qj_clipboard_sync_default_name(path, true) else { return nil }
            defer { qj_string_free(pointer) }
            return String(cString: pointer)
        }
    }

    static func start(userDirectory: String, name: String) -> Bool {
        userDirectory.withCString { path in
            name.withCString { deviceName in
                "iOS".withCString { model in qj_clipboard_sync_start(path, deviceName, model, 500) }
            }
        }
    }

    static func stop() { qj_clipboard_sync_stop() }

    static func info() -> SyncInfo? {
        guard let pointer = qj_clipboard_sync_info() else { return nil }
        defer { qj_string_free(pointer) }
        return try? JSONDecoder().decode(SyncInfo.self, from: Data(String(cString: pointer).utf8))
    }

    static func beginPairing() -> String? {
        guard let pointer = qj_clipboard_sync_begin_pairing() else { return nil }
        defer { qj_string_free(pointer) }
        return String(cString: pointer)
    }

    static func join(address: String, code: String) -> Bool {
        address.withCString { host in code.withCString { qj_clipboard_sync_join(host, $0) } }
    }

    static func devices() -> SyncInventory {
        guard let pointer = qj_clipboard_sync_devices() else { return SyncInventory(peers: [], nearby: []) }
        defer { qj_string_free(pointer) }
        return (try? JSONDecoder().decode(SyncInventory.self, from: Data(String(cString: pointer).utf8))) ?? SyncInventory(peers: [], nearby: [])
    }

    static func poll() -> SyncEvent? {
        guard let pointer = qj_clipboard_sync_poll(0) else { return nil }
        defer { qj_string_free(pointer) }
        return try? JSONDecoder().decode(SyncEvent.self, from: Data(String(cString: pointer).utf8))
    }

    static func startRelay(address: String, token: String) -> Bool {
        address.withCString { host in token.withCString { qj_clipboard_relay_start(host, $0) } }
    }

    static func stopRelay() { qj_clipboard_relay_stop() }

    static func joinRelay(address: String, token: String, target: String, code: String) -> Bool {
        address.withCString { host in token.withCString { secret in
            target.withCString { device in code.withCString { qj_clipboard_relay_join(host, secret, device, $0) } }
        } }
    }

    static func syncRelay(address: String, token: String, target: String) -> Bool {
        address.withCString { host in token.withCString { secret in
            target.withCString { qj_clipboard_relay_sync_peer(host, secret, $0) }
        } }
    }

    static func history(userDirectory: String) -> [ClipboardHistoryItem] {
        let request = #"{"op":"list"}"#
        guard let pointer = userDirectory.withCString({ path in
            request.withCString { qj_store_clipboard(path, $0, 500) }
        }) else { return [] }
        defer { qj_string_free(pointer) }
        return (try? JSONDecoder().decode([ClipboardHistoryItem].self, from: Data(String(cString: pointer).utf8))) ?? []
    }

    static func addText(_ text: String, userDirectory: String) {
        guard let request = try? JSONEncoder().encode(ClipboardAddRequest(op: "add", text: text)) else { return }
        let json = String(decoding: request, as: UTF8.self)
        let response = userDirectory.withCString { path in
            json.withCString { qj_store_clipboard(path, $0, 500) }
        }
        if let response { qj_string_free(response) }
        qj_clipboard_sync_changed()
    }

    static func addImage(_ data: Data, userDirectory: String) {
        let response = data.withUnsafeBytes { buffer in
            userDirectory.withCString { path in
                "png".withCString { extensionName in
                    qj_store_clipboard_add_image(
                        path, buffer.bindMemory(to: UInt8.self).baseAddress,
                        data.count, extensionName, 500
                    )
                }
            }
        }
        if let response { qj_string_free(response) }
        qj_clipboard_sync_changed()
    }
}

private struct ClipboardAddRequest: Encodable {
    let op: String
    let text: String
}

private struct SyncInfo: Decodable, Sendable {
    let id: String
    let port: UInt16
}

private struct SyncInventory: Decodable, Sendable {
    let peers: [SyncPeer]
    let nearby: [NearbyDevice]
}

private struct SyncPeer: Decodable, Sendable, Identifiable {
    let id: String
    let name: String
    let status: String
}

private struct NearbyDevice: Decodable, Sendable, Identifiable {
    let id: String
    let name: String
    let model: String
    let address: String
}

private struct ClipboardHistoryItem: Decodable, Sendable {
    let text: String
    let image: String?
}

private struct SyncEvent: Decodable, Sendable {
    let type: String
    let text: String?
    let kind: String?
    var statusText: String {
        switch type {
        case "paired": "设备已配对。"
        case "pair_failed": "配对失败。"
        case "finished": kind == "image" ? "已收到图片。" : "同步已完成。"
        case "failed": "同步失败或连接中断。"
        case "progress": "正在传输剪贴板内容…"
        default: "设备列表已更新。"
        }
    }
}
