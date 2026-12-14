import SwiftUI
import UIKit

@MainActor
struct QingjianMainView: View {
    @Environment(\.colorScheme) private var colorScheme
    @State private var dataStatus = "正在检查随包词库…"
    @State private var dataReady = false

    var body: some View {
        TabView {
            Tab("开始", systemImage: "keyboard") {
                NavigationStack {
                    home
                        .navigationTitle("青简")
                        .navigationBarTitleDisplayMode(.large)
                }
            }
            Tab("输入", systemImage: "slider.horizontal.3") {
                NavigationStack {
                    InputSettingsView()
                        .navigationTitle("输入设置")
                }
            }
            Tab("AI", systemImage: "sparkles") {
                NavigationStack {
                    AISettingsView()
                        .navigationTitle("AI 服务")
                }
            }
            Tab("同步", systemImage: "arrow.triangle.2.circlepath.icloud") {
                NavigationStack {
                    ClipboardSyncView()
                        .navigationTitle("剪贴板同步")
                }
            }
            Tab("关于", systemImage: "info.circle") {
                NavigationStack {
                    AboutView()
                        .navigationTitle("关于青简")
                }
            }
        }
        .task(installData)
    }

    private var home: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                GlassEffectContainer(spacing: 14) {
                    VStack(alignment: .leading, spacing: 12) {
                        Label("社区 iOS 移植版", systemImage: "character.book.closed.fill")
                            .font(.headline)
                            .foregroundStyle(.tint)
                        Text("本地输入由青简官方 Rust 核心驱动。")
                            .font(.title3.weight(.semibold))
                        Text("非青简官方 iOS 应用。键盘数据只保存在本机和你的 App Group。")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(20)
                    .glassEffect(.regular.interactive(), in: RoundedRectangle(cornerRadius: 26))
                }

                GroupBox {
                    VStack(alignment: .leading, spacing: 14) {
                        Label(dataStatus, systemImage: dataReady ? "checkmark.circle.fill" : "externaldrive")
                            .foregroundStyle(dataReady ? .green : .secondary)
                        Text("首次启动会把官方词库复制到共享容器，供主应用与键盘扩展共同使用。")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                } label: {
                    Text("本地引擎")
                }

                GroupBox("启用系统键盘") {
                    VStack(alignment: .leading, spacing: 12) {
                        Label("设置 → 通用 → 键盘 → 键盘 → 添加新键盘 → 青简", systemImage: "1.circle")
                        Label("选择青简并开启“允许完全访问”", systemImage: "2.circle")
                        Text("完全访问用于读取 App Group 词库、共享设置和用户词频。AI 与剪贴板同步默认关闭，开启后仍只在对应操作时联网。")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }

                NavigationLink {
                    AISettingsView()
                } label: {
                    Label("配置可选 AI 服务", systemImage: "sparkles")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.glassProminent)

                Text("最低要求：iOS 26 / iPadOS 26。支持 iPhone、iPad 与系统深色模式。")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            .padding(20)
        }
        .background(Color(uiColor: .systemGroupedBackground))
        .preferredColorScheme(colorScheme)
    }

    @MainActor
    private func installData() async {
        let result = await Task.detached(priority: .utility) { () -> (Bool, String?) in
            do {
                _ = try QingjianPaths.installBundledData()
                return (true, nil)
            } catch {
                return (false, error.localizedDescription)
            }
        }.value

        if result.0 {
            dataReady = true
            dataStatus = "官方词库已安装"
        } else {
            dataReady = false
            dataStatus = result.1 ?? "词库安装失败"
        }
    }
}

@MainActor
private struct AboutView: View {
    var body: some View {
        List {
            Section("项目") {
                LabeledContent("版本", value: Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "开发版")
                LabeledContent("系统要求", value: "iOS 26 / iPadOS 26")
                LabeledContent("引擎", value: "Qingjian Rust Core")
            }
            Section("开源与来源") {
                Link("iOS 移植仓库", destination: URL(string: "https://github.com/jiajia2222/Qingjian-iOS")!)
                Link("青简上游项目", destination: URL(string: "https://github.com/qingjian-team/qingjian")!)
                Text("本项目由社区维护，与青简官方团队无隶属关系。核心代码保留 GPL-3.0-or-later 许可；随包词库、模型和 Emoji 数据保留各自来源及许可。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
            Section("隐私") {
                Text("本地输入默认离线。只有显式打开 AI 联想后，输入上下文才会发送到你配置的服务；翻译和 AI 操作由你主动触发。API Key 保存在 Keychain。")
                    .font(.footnote)
            }
        }
    }
}
