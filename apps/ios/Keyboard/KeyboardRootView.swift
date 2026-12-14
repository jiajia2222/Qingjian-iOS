import Observation
import SwiftUI
import UIKit

@MainActor
struct KeyboardRootView: View {
    @Bindable var model: KeyboardModel
    @State private var cursorDragStep = 0

    var body: some View {
        VStack(spacing: 7) {
            statusAndActions
            if let activePanel = model.activePanel {
                catalogPanel(group: activePanel)
            } else {
                candidateBar
                keyboardRows
            }
        }
        .padding(.horizontal, 5)
        .padding(.top, 7)
        .padding(.bottom, 5)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Color(uiColor: .systemBackground))
        .preferredColorScheme(nil)
    }

    private var statusAndActions: some View {
        HStack(spacing: 8) {
            Button { model.togglePanel("符号") } label: {
                Image(systemName: "square.grid.3x3.fill")
                    .frame(width: 36, height: 32)
            }
            .accessibilityLabel("符号与表情")

            if model.frame.preedit.isEmpty {
                Text(model.status)
                    .font(.caption2)
                    .lineLimit(1)
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
            } else {
                Text(model.frame.preedit)
                    .font(.system(size: 15, weight: .medium, design: .rounded))
                    .lineLimit(1)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }

            Button { model.togglePanel("表情") } label: {
                Image(systemName: "face.smiling")
                    .frame(width: 34, height: 32)
            }
            .accessibilityLabel("表情")
            Button { model.toggleEnglish() } label: {
                Text(model.isEnglish ? "EN" : "中")
                    .font(.caption.weight(.bold))
                    .frame(width: 38, height: 32)
            }
            .accessibilityLabel(model.isEnglish ? "切换中文" : "切换英文")
        }
        .buttonStyle(.plain)
        .foregroundStyle(.primary)
    }

    private var candidateBar: some View {
        HStack(spacing: 7) {
            if !model.frame.preedit.isEmpty {
                Text(model.frame.preedit)
                    .font(.system(size: 14, weight: .medium, design: .rounded))
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
                    .padding(.horizontal, 5)
            }
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 4) {
                    ForEach(Array(model.frame.candidates.enumerated()), id: \.offset) { index, candidate in
                        Button(candidate.text) { model.selectCandidate(index) }
                            .font(.system(size: 17, weight: index == 0 ? .semibold : .regular))
                            .foregroundStyle(index == 0 ? Color.accentColor : Color.primary)
                            .padding(.horizontal, 8)
                            .frame(minHeight: 34)
                            .accessibilityHint(candidate.senses.first?.text ?? "")
                    }
                }
            }
            if model.frame.candidates.isEmpty && model.frame.preedit.isEmpty {
                Text("青简")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .frame(height: 36)
    }

    @ViewBuilder
    private var keyboardRows: some View {
        if InputPreferences.current.scheme == .nineKey {
            nineKeyRows
        } else {
            alphabetRows
        }
    }

    private var alphabetRows: some View {
        VStack(spacing: 7) {
            keyRow(Array("qwertyuiop").map(String.init))
            keyRow(Array("asdfghjkl").map(String.init), sideInset: 16)
            HStack(spacing: 5) {
                actionKey(model.isShifted ? "shift.fill" : "shift", width: 42) { model.toggleShift() }
                ForEach(Array("zxcvbnm").map(String.init), id: \.self) { key in letterKey(key) }
                backspaceKey
            }
            bottomRow
        }
    }

    private var nineKeyRows: some View {
        VStack(spacing: 7) {
            keyRow(["1", "2", "3"])
            keyRow(["4", "5", "6"])
            keyRow(["7", "8", "9"])
            bottomRow
        }
    }

    private func keyRow(_ keys: [String], sideInset: CGFloat = 0) -> some View {
        HStack(spacing: 5) {
            ForEach(keys, id: \.self) { key in
                letterKey(key)
            }
        }
        .padding(.horizontal, sideInset)
    }

    private func letterKey(_ key: String) -> some View {
        Button { model.type(key) } label: {
            Text(model.isEnglish && model.isShifted ? key.uppercased() : key)
                .font(.system(size: 22, weight: .regular, design: .rounded))
                .frame(maxWidth: .infinity, minHeight: 43)
                .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 7))
                .overlay(alignment: .bottomTrailing) {
                    if let hint = letterHint(for: key) {
                        Text(hint)
                            .font(.system(size: 7))
                            .foregroundStyle(.tertiary)
                            .padding(3)
                    }
                }
        }
        .buttonStyle(.plain)
        .disabled(!model.isReady)
    }

    private var bottomRow: some View {
        HStack(spacing: 5) {
            smallKey("123", width: 48) { model.togglePanel("符号") }
            smallKey("，", width: 39) { model.punctuation("，") }
            spaceKey
            smallKey("。", width: 39) { model.punctuation("。")}
            if model.needsInputModeSwitchKey {
                smallKey("globe", width: 38, isSymbol: true) {
                    (model.controller as? KeyboardViewController)?.advanceKeyboard()
                }
            }
            smallKey("return", width: 52) { model.punctuation("\n") }
        }
    }

    private var backspaceKey: some View {
        Image(systemName: "delete.left")
            .font(.system(size: 18, weight: .medium))
            .frame(width: 44, height: 43)
            .background(Color(uiColor: .tertiarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 7))
            .contentShape(RoundedRectangle(cornerRadius: 7))
            .onTapGesture { model.backspace() }
            .onLongPressGesture(minimumDuration: 0.35, pressing: model.setBackspaceHeld, perform: {})
            .accessibilityLabel("删除")
    }

    private var spaceKey: some View {
        Text("空格")
            .font(.system(size: 14))
            .frame(maxWidth: .infinity, minHeight: 43)
            .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 7))
            .contentShape(RoundedRectangle(cornerRadius: 7))
            .onTapGesture { model.space() }
            .gesture(DragGesture(minimumDistance: 12).onChanged { value in
                guard model.frame.preedit.isEmpty else { return }
                let step = Int(value.translation.width / 16)
                let delta = step - cursorDragStep
                if delta != 0 { model.moveCursor(by: delta); cursorDragStep = step }
            }.onEnded { _ in cursorDragStep = 0 })
            .accessibilityLabel("空格；左右滑动移动光标")
    }

    private func smallKey(_ label: String, width: CGFloat, isSymbol: Bool = false, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Group {
                if isSymbol { Image(systemName: label) }
                else { Text(label) }
            }
            .font(.system(size: 13, weight: .medium))
            .frame(width: width, height: 43)
            .background(Color(uiColor: .tertiarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 7))
        }
        .buttonStyle(.plain)
    }

    private func actionKey(_ symbol: String, width: CGFloat, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: symbol)
                .frame(width: width, height: 43)
                .background(Color(uiColor: .tertiarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 7))
        }
        .buttonStyle(.plain)
    }

    private func catalogPanel(group: String) -> some View {
        VStack(spacing: 5) {
            HStack {
                Text(group).font(.headline)
                Spacer()
                Button("完成") { model.togglePanel(group) }
            }
            .padding(.horizontal, 5)
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 8) {
                    ForEach(model.catalog.filter { $0.group == group }) { section in
                        Text(section.name)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)
                        LazyVGrid(columns: [GridItem(.adaptive(minimum: 38), spacing: 4)], spacing: 4) {
                            ForEach(Array(section.items.enumerated()), id: \.offset) { _, item in
                                Button(item) { model.insertCatalogItem(item) }
                                    .font(.system(size: 22))
                                    .frame(maxWidth: .infinity, minHeight: 38)
                                    .buttonStyle(.plain)
                            }
                        }
                    }
                }
                .padding(.horizontal, 5)
            }
        }
    }

    private func letterHint(for key: String) -> String? {
        guard InputPreferences.current.scheme == .nineKey else { return nil }
        let hints = ["2": "ABC", "3": "DEF", "4": "GHI", "5": "JKL", "6": "MNO", "7": "PQRS", "8": "TUV", "9": "WXYZ"]
        return hints[key]
    }
}
