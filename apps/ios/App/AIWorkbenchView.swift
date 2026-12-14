import Foundation
import SwiftUI
import UIKit

@MainActor
struct AIWorkbenchView: View {
    @State private var input = ""
    @State private var output = ""
    @State private var action: WorkbenchAction = .translate
    @State private var translationTarget: TranslationTarget = .english
    @State private var engine: QingjianEngine?
    @State private var requestTask: Task<Void, Never>?
    @State private var status = "正在准备青简引擎…"
    @State private var isBusy = false

    var body: some View {
        Form {
            Section("操作") {
                Picker("AI 工具", selection: $action) {
                    ForEach(WorkbenchAction.allCases) { item in
                        Text(item.title).tag(item)
                    }
                }
                .pickerStyle(.segmented)
                if action == .translate {
                    Picker("目标语言", selection: $translationTarget) {
                        ForEach(TranslationTarget.allCases) { target in
                            Text(target.title).tag(target)
                        }
                    }
                }
            }

            Section("输入文本") {
                TextEditor(text: $input)
                    .frame(minHeight: 120)
                    .accessibilityLabel("待处理文本")
                Button(isBusy ? "取消请求" : action.buttonTitle) {
                    if isBusy { cancel() }
                    else { runAction() }
                }
                .buttonStyle(.glassProminent)
                .disabled(!isBusy && input.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            }

            Section("结果") {
                if output.isEmpty && isBusy {
                    ProgressView(status)
                } else if output.isEmpty {
                    Text(status).foregroundStyle(.secondary)
                } else {
                    Text(output)
                        .textSelection(.enabled)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Button("复制结果") {
                        UIPasteboard.general.string = output
                    }
                }
            }

            Section {
                Text("翻译调用青简 Rust 核心配置的 OpenAI 兼容服务；润色与续写走同一服务的流式 Chat Completions 接口。请求可取消并受超时设置约束。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
        .navigationTitle("AI 工具")
        .navigationBarTitleDisplayMode(.inline)
        .task { await prepareEngine() }
        .onDisappear { cancel() }
    }

    @MainActor
    private func prepareEngine() async {
        let cloud = AISettings.configuration()
        let result = await Task.detached(priority: .userInitiated) { () -> (QingjianEngine?, String?) in
            do {
                return (
                    try QingjianEngine(
                        dataDirectory: QingjianPaths.sharedRoot().appending(path: "Data", directoryHint: .isDirectory),
                        userDirectory: try QingjianPaths.userDirectory(),
                        cloud: cloud
                    ),
                    nil
                )
            } catch {
                return (nil, error.localizedDescription)
            }
        }.value
        engine = result.0
        status = result.1 ?? (result.0 == nil ? "引擎不可用。" : "填写 AI 服务配置后即可开始。")
    }

    private func runAction() {
        guard let configuration = AISettings.configuration() else {
            status = "请先在 AI 服务设置中填写 Base URL、模型和 API Key。"
            return
        }
        output = ""
        status = "正在请求…"
        isBusy = true
        let text = input
        let selectedAction = action
        requestTask = Task {
            do {
                if selectedAction == .translate {
                    try await translate(text, target: translationTarget.rawValue, timeoutMS: configuration.timeoutMS)
                } else {
                    try await AIStreamingClient.generate(
                        action: selectedAction,
                        text: text,
                        configuration: configuration
                    ) { delta in
                        output += delta
                    }
                }
                status = output.isEmpty ? "服务返回了空结果。" : "已完成。"
            } catch is CancellationError {
                status = "已取消请求。"
            } catch {
                status = "请求失败：\(error.localizedDescription)"
            }
            isBusy = false
            requestTask = nil
        }
    }

    @MainActor
    private func translate(_ text: String, target: String, timeoutMS: UInt64) async throws {
        guard let engine, engine.translate(text, target: target) else {
            throw WorkbenchError.translationUnavailable
        }
        let steps = max(1, Int(timeoutMS / 80))
        for _ in 0..<steps {
            try Task.checkCancellation()
            if let result = engine.pollTranslation() {
                output = result
                return
            }
            try await Task.sleep(for: .milliseconds(80))
        }
        engine.cancelTranslation()
        throw WorkbenchError.timedOut
    }

    private func cancel() {
        requestTask?.cancel()
        engine?.cancelTranslation()
        isBusy = false
    }
}

private enum TranslationTarget: String, CaseIterable, Identifiable, Sendable {
    case english = "en"
    case japanese = "ja"
    case spanish = "es"
    case vietnamese = "vi"
    case german = "de"

    var id: String { rawValue }
    var title: String {
        switch self {
        case .english: "英语"
        case .japanese: "日语"
        case .spanish: "西班牙语"
        case .vietnamese: "越南语"
        case .german: "德语"
        }
    }
}

private enum WorkbenchAction: String, CaseIterable, Identifiable, Sendable {
    case translate
    case polish
    case continueWriting

    var id: String { rawValue }
    var title: String {
        switch self {
        case .translate: "翻译"
        case .polish: "润色"
        case .continueWriting: "续写"
        }
    }
    var buttonTitle: String { "开始\(title)" }
    var systemPrompt: String {
        switch self {
        case .translate: "请翻译用户提供的文本，保留原意与格式，只返回译文。"
        case .polish: "请润色用户提供的中文文本，保留事实和原意，只返回修改后的文本。"
        case .continueWriting: "请根据用户提供的文本自然续写，保持原有语气与风格，只返回续写内容。"
        }
    }
}

private enum AIStreamingClient {
    static func generate(
        action: WorkbenchAction,
        text: String,
        configuration: CloudConfiguration,
        onDelta: @escaping @MainActor @Sendable (String) -> Void
    ) async throws {
        guard let base = URL(string: configuration.baseURL),
              ["https", "http"].contains(base.scheme ?? ""),
              base.host != nil else { throw WorkbenchError.invalidBaseURL }
        let endpoint = base.appending(path: "chat/completions")
        var request = URLRequest(url: endpoint)
        request.httpMethod = "POST"
        request.timeoutInterval = TimeInterval(configuration.timeoutMS) / 1_000
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("Bearer \(configuration.apiKey)", forHTTPHeaderField: "Authorization")
        request.httpBody = try JSONEncoder().encode(ChatRequest(
            model: configuration.model,
            stream: true,
            messages: [
                ChatMessage(role: "system", content: action.systemPrompt),
                ChatMessage(role: "user", content: text),
            ]
        ))

        let (bytes, response) = try await URLSession.shared.bytes(for: request)
        guard let response = response as? HTTPURLResponse,
              (200..<300).contains(response.statusCode) else {
            throw WorkbenchError.serverRejected((response as? HTTPURLResponse)?.statusCode ?? 0)
        }

        for try await line in bytes.lines {
            try Task.checkCancellation()
            guard line.hasPrefix("data:") else { continue }
            let payload = line.dropFirst(5).trimmingCharacters(in: .whitespaces)
            if payload == "[DONE]" { break }
            guard let data = payload.data(using: .utf8),
                  let chunk = try? JSONDecoder().decode(ChatChunk.self, from: data),
                  let delta = chunk.choices.first?.delta.content,
                  !delta.isEmpty else { continue }
            await onDelta(delta)
        }
    }
}

private struct ChatRequest: Encodable {
    let model: String
    let stream: Bool
    let messages: [ChatMessage]
}

private struct ChatMessage: Encodable {
    let role: String
    let content: String
}

private struct ChatChunk: Decodable {
    let choices: [Choice]
    struct Choice: Decodable {
        let delta: Delta
    }
    struct Delta: Decodable {
        let content: String?
    }
}

private enum WorkbenchError: LocalizedError {
    case translationUnavailable
    case timedOut
    case invalidBaseURL
    case serverRejected(Int)

    var errorDescription: String? {
        switch self {
        case .translationUnavailable: "翻译服务未启动，请检查 AI 设置中的 API Key 和连通性。"
        case .timedOut: "请求超时。"
        case .invalidBaseURL: "Base URL 格式不正确。"
        case let .serverRejected(status): "服务返回 HTTP \(status)。"
        }
    }
}
