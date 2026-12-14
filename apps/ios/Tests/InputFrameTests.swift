import Foundation
import XCTest
@testable import Qingjian

final class InputFrameTests: XCTestCase {
    func testDecodesRustCandidateFrame() throws {
        let json = #"{"commit":"你好","replace":0,"preedit":"nihao","preedit_cursor":5,"preedit_pinned":[0,0],"notice":"","pinyin_choices":[],"candidates":[{"text":"你好","senses":[],"forgettable":false,"cloud":false,"contact":false,"diff_utf16":[]}],"expression":false,"single_chars":false,"rescoring_pending":false}"#
        let frame = try JSONDecoder().decode(InputFrame.self, from: Data(json.utf8))
        XCTAssertEqual(frame.commit, "你好")
        XCTAssertEqual(frame.preedit, "nihao")
        XCTAssertEqual(frame.candidates.first?.text, "你好")
    }

    func testEmptyFrameIsSafeForKeyboardStartup() {
        XCTAssertTrue(InputFrame.empty.candidates.isEmpty)
        XCTAssertEqual(InputFrame.empty.commit, "")
    }
}
