import QingjianCoreFFI
import SwiftUI

@MainActor
struct InputSettingsView: View {
    @AppStorage("input.scheme", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var selectedScheme = InputScheme.fullPinyin.rawValue
    @AppStorage("input.shuangpin", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var shuangpin = "xiaohe"
    @AppStorage("input.traditional", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var traditional = false
    @AppStorage("keyboard.height", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var keyboardHeight = 0.32
    @AppStorage("keyboard.haptics", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var haptics = true
    @AppStorage("keyboard.sound", store: UserDefaults(suiteName: QingjianPaths.appGroup))
    private var keySound = false
    @State private var shuangpinChoices: [ShuangpinChoice] = []

    var body: some View {
        Form {
            Section("输入方案") {
                Picker("当前方案", selection: $selectedScheme) {
                    ForEach(InputScheme.allCases) { scheme in
                        Text(scheme.title).tag(scheme.rawValue)
                    }
                }
                if selectedScheme == InputScheme.shuangpin.rawValue {
                    Picker("双拼方案", selection: $shuangpin) {
                        ForEach(shuangpinChoices) { choice in
                            Text(choice.label).tag(choice.key)
                        }
                    }
                }
                Toggle("繁体输出", isOn: $traditional)
            }

            Section("键盘") {
                VStack(alignment: .leading) {
                    LabeledContent("高度", value: "\(Int(keyboardHeight * 100))%")
                    Slider(value: $keyboardHeight, in: 0.25...0.48, step: 0.01)
                        .accessibilityLabel("键盘高度")
                Toggle("按键触觉反馈", isOn: $haptics)
                Toggle("按键声音", isOn: $keySound)
                }
                Text("键盘会依据设备宽度与横竖屏自动排布；候选词保持横向滚动。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section("数据") {
                LabeledContent("学习记录", value: "本机保存")
                LabeledContent("外接键盘", value: "由 iOS 系统管理")
                Text("词库导入、备份恢复、统计与词语管理仍在移植中。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
        .task {
            shuangpinChoices = CoreSettings.shuangpinChoices()
        }
    }
}

private struct ShuangpinChoice: Decodable, Identifiable {
    let key: String
    let label: String
    var id: String { key }
}

private enum CoreSettings {
    static func shuangpinChoices() -> [ShuangpinChoice] {
        guard let pointer = qj_store_shuangpin_choices() else { return [] }
        defer { qj_string_free(pointer) }
        return (try? JSONDecoder().decode([ShuangpinChoice].self, from: Data(String(cString: pointer).utf8))) ?? []
    }
}
