import XCTest
import RiceMathVerify

final class SmokeTests: XCTestCase {
    func testAbsoluteError() throws {
        let value = try RiceMathVerify.absError(expected: 1.0, got: 1.5)
        XCTAssertEqual(value, 0.5)
    }
}
