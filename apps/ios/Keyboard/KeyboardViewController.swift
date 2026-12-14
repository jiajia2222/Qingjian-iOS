import SwiftUI
import UIKit

@MainActor
final class KeyboardViewController: UIInputViewController {
    private var host: UIHostingController<KeyboardRootView>?
    private var model: KeyboardModel?
    private var heightConstraint: NSLayoutConstraint?

    override func viewDidLoad() {
        super.viewDidLoad()
        let model = KeyboardModel(controller: self)
        self.model = model
        let host = UIHostingController(rootView: KeyboardRootView(model: model))
        self.host = host
        addChild(host)
        view.addSubview(host.view)
        host.view.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            host.view.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            host.view.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            host.view.topAnchor.constraint(equalTo: view.topAnchor),
            host.view.bottomAnchor.constraint(equalTo: view.bottomAnchor),
        ])
        host.didMove(toParent: self)
        view.backgroundColor = .systemBackground
        installHeightConstraint()
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        model?.refreshContext()
        updateKeyboardHeight()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        updateKeyboardHeight()
    }

    override func viewWillDisappear(_ animated: Bool) {
        super.viewWillDisappear(animated)
        model?.flush()
    }

    override func textWillChange(_ textInput: (any UITextInput)?) {
        super.textWillChange(textInput)
        model?.refreshContext()
    }

    override func textDidChange(_ textInput: (any UITextInput)?) {
        super.textDidChange(textInput)
        model?.refreshContext()
    }

    func advanceKeyboard() {
        advanceToNextInputMode()
    }

    private func installHeightConstraint() {
        let constraint = view.heightAnchor.constraint(equalToConstant: 280)
        constraint.priority = NSLayoutConstraint.Priority(rawValue: 999)
        constraint.identifier = "QingjianKeyboardHeight"
        constraint.isActive = true
        heightConstraint = constraint
    }

    private func updateKeyboardHeight() {
        guard let screen = view.window?.windowScene?.screen else { return }
        let fraction = UserDefaults(suiteName: QingjianPaths.appGroup)?.object(forKey: "keyboard.height") as? Double ?? 0.32
        let height = min(max(screen.bounds.height * fraction, 235), 390)
        heightConstraint?.constant = height
        preferredContentSize = CGSize(width: view.bounds.width, height: height)
    }
}
