import QingjianCoreFFI
import SwiftUI

@MainActor
struct AISettingsView: View {
    @AppStorage("ai.baseURL", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var baseURL = "https://api.openai.com/v1"
    @AppStorage("ai.model", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var model = "gpt-4o-mini"
    @AppStorage("ai.predictionEnabled", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var predictionEnabled = false
    @AppStorage("ai.timeoutSeconds", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var timeoutSeconds = 10.0
    @State private var apiKey = KeychainStore.loadAPIKey() ?? ""
    @State private var status: String?
    @State private var models: [RemoteModel] = []
    @State private var isBusy = false

    var body: some View {
        Form {
            Section("兼容 OpenAI 的服务") {
                TextField("Base URL", text: $baseURL)
                    .textInputAutocapitalization(.never)
                    .keyboardType(.URL)
                    .autocorrectionDisabled()
                TextField("模型名称", text: $model)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                SecureField("API Key", text: $apiKey)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                Button("保存设置") { save() }
                    .disabled(isBusy)
            }

            Section("服务预设") {
                preset("OpenAI", url: "https://api.openai.com/v1", model: "gpt-4o-mini")
                preset("Groq", url: "https://api.groq.com/openai/v1", model: "llama-3.3-70b-versatile")
                preset("OpenRouter", url: "https://openrouter.ai/api/v1", model: "openai/gpt-4o-mini")
                preset("DeepSeek", url: "https://api.deepseek.com/v1", model: "deepseek-chat")
                preset("Ollama", url: "http://localhost:11434/v1", model: "llama3.2")
            }

            Section("AI 工具") {
                NavigationLink("翻译、润色与续写") {
                    AIWorkbenchView()
                }
                Text("工具请求仅在你点下操作按钮后发送；翻译复用青简 Rust 核心，润色和续写以流式方式显示。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section("联想与请求") {
                Toggle("云端候选联想", isOn: $predictionEnabled)
                Text("默认关闭。开启后，青简会把当前输入和附近文本发送至上面配置的服务；密码框和私密输入不会发送。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                LabeledContent("请求超时", value: "\(Int(timeoutSeconds)) 秒")
                Slider(value: $timeoutSeconds, in: 3...60, step: 1)
                HStack {
                    Button(isBusy ? "正在测试…" : "测试连接") { testConnection() }
                        .disabled(isBusy)
                    Button(isBusy ? "正在获取…" : "获取模型列表") { fetchModels() }
                        .disabled(isBusy)
                }
            }

            if !models.isEmpty {
                Section("可用模型") {
                    ForEach(models) { remoteModel in
                        Button(remoteModel.id) { model = remoteModel.id }
                            .foregroundStyle(.primary)
                    }
                }
            }

            if let status {
                Section("状态") { Text(status).font(.footnote) }
            }

            Section {
                Text("API Key 只存于 Keychain。AI 仅使用你自行配置的服务；无需账户，也不会向青简服务器上传输入内容。网络功能需要在系统键盘设置中开启“允许完全访问”。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private func preset(_ title: String, url: String, model presetModel: String) -> some View {
        Button {
            baseURL = url
            model = presetModel
        } label: {
            HStack {
                Text(title)
                Spacer()
                if baseURL == url { Image(systemName: "checkmark").foregroundStyle(.tint) }
            }
        }
        .foregroundStyle(.primary)
    }

    private func save() {
        do {
            let key = apiKey.trimmingCharacters(in: .whitespacesAndNewlines)
            if key.isEmpty { try KeychainStore.deleteAPIKey() }
            else { try KeychainStore.saveAPIKey(key) }
            status = "已保存。键盘下次启动时会读取新配置。"
        } catch {
            status = error.localizedDescription
        }
    }

    private func testConnection() {
        save()
        guard let configuration = AISettings.configuration() else {
            status = "请先填写 API Key。"
            return
        }
        isBusy = true
        Task {
            let message = await Task.detached(priority: .utility) {
                CloudTester.test(configuration)
            }.value
            status = message
            isBusy = false
        }
    }

    private func fetchModels() {
        save()
        let currentURL = baseURL
        let currentKey = apiKey
        guard !currentKey.isEmpty,
              let url = URL(string: currentURL),
              let scheme = url.scheme, ["https", "http"].contains(scheme),
              url.host != nil else {
            status = "请检查 Base URL 与 API Key。"
            return
        }
        let modelsURL = url.appending(path: "models")
        isBusy = true
        Task {
            do {
                var request = URLRequest(url: modelsURL)
                request.httpMethod = "GET"
                request.timeoutInterval = timeoutSeconds
                request.setValue("Bearer \(currentKey)", forHTTPHeaderField: "Authorization")
                let (data, response) = try await URLSession.shared.data(for: request)
                guard let response = response as? HTTPURLResponse,
                      (200..<300).contains(response.statusCode) else {
                    throw ModelFetchError.serverRejected
                }
                models = try JSONDecoder().decode(ModelList.self, from: data).data.sorted { $0.id < $1.id }
                status = "获取到 \(models.count) 个模型。"
            } catch {
                status = "获取模型失败：\(error.localizedDescription)"
            }
            isBusy = false
        }
    }
}

private enum CloudTester {
    static func test(_ configuration: CloudConfiguration) -> String {
        guard let data = try? JSONEncoder().encode(configuration) else { return "无法编码 AI 配置。" }
        let json = String(decoding: data, as: UTF8.self)
        guard let pointer = json.withCString({ qj_cloud_test_connection($0) }) else {
            return "连接测试失败。"
        }
        defer { qj_string_free(pointer) }
        return String(cString: pointer)
    }
}

private struct ModelList: Decodable {
    let data: [RemoteModel]
}

private struct RemoteModel: Decodable, Identifiable {
    let id: String
}

private enum ModelFetchError: LocalizedError {
    case serverRejected
    var errorDescription: String? { "服务拒绝了模型列表请求或返回了非成功状态。" }
}
