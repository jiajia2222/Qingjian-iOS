import Foundation

struct InputFrame: Decodable, Sendable {
    let commit: String
    let replace: Int
    let preedit: String
    let preeditCursor: Int
    let pinyinChoices: [String]
    let candidates: [InputCandidate]
    let notice: String
    let expression: Bool
    let singleChars: Bool

    enum CodingKeys: String, CodingKey {
        case commit, replace, preedit, notice, expression, candidates
        case preeditCursor = "preedit_cursor"
        case pinyinChoices = "pinyin_choices"
        case singleChars = "single_chars"
    }

    static let empty = InputFrame(
        commit: "", replace: 0, preedit: "", preeditCursor: 0,
        pinyinChoices: [], candidates: [], notice: "", expression: false, singleChars: false
    )

    private init(
        commit: String, replace: Int, preedit: String, preeditCursor: Int,
        pinyinChoices: [String], candidates: [InputCandidate], notice: String,
        expression: Bool, singleChars: Bool
    ) {
        self.commit = commit
        self.replace = replace
        self.preedit = preedit
        self.preeditCursor = preeditCursor
        self.pinyinChoices = pinyinChoices
        self.candidates = candidates
        self.notice = notice
        self.expression = expression
        self.singleChars = singleChars
    }
}

struct InputCandidate: Decodable, Sendable, Identifiable {
    let text: String
    let forgettable: Bool
    let cloud: Bool
    let senses: [InputSense]
    var id: String { text }
}

struct InputSense: Decodable, Sendable {
    let pos: String?
    let text: String
    let reading: String?
    let fresh: Bool
}
