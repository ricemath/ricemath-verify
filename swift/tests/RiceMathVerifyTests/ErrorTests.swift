import XCTest
import RiceMathVerify

final class ErrorTests: XCTestCase {
    func testErrorsExposeKindAndField() throws {
        do {
            _ = try RiceMathVerify.relError(expected: 0.0, got: 1.0)
            XCTFail("no error for relError(0, 1)")
        } catch let error as VerifyError {
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "expected")
        }
        do {
            _ = try RiceMathVerify.absError(expected: Double.nan, got: 1.0)
            XCTFail("no error for NaN")
        } catch let error as VerifyError {
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "expected")
        }
        do {
            _ = try RiceMathVerify.absError(expected: Float(1), got: Float.infinity)
            XCTFail("no error for inf")
        } catch let error as VerifyError {
            XCTAssertEqual(error.field, "got")
        }
        XCTAssertEqual(try RiceMathVerify.absError(expected: 1.0, got: 1.5), 0.5)
        XCTAssertEqual(try RiceMathVerify.ulpDistance(1.0, 1.0.nextUp), 1)
        XCTAssertNil(try RiceMathVerify.ulpDistance(Double.nan, 1.0))
        XCTAssertTrue(try RiceMathVerify.check(RiceMathVerify.absRel(abs: 0.1), expected: 1.0, got: 1.05))
        XCTAssertFalse(try RiceMathVerify.check(RiceMathVerify.absRel(abs: 0.01), expected: 1.0, got: 1.05))
        let tier = try RiceMathVerify.firstPassing(
            [RiceMathVerify.ulps(0), RiceMathVerify.absRel(abs: 0.1)],
            expected: 1.0,
            got: 1.05
        )
        XCTAssertTrue(tier.present)
        XCTAssertEqual(tier.value, 1)
        XCTAssertFalse(try RiceMathVerify.version().isEmpty)
        XCTAssertEqual(RiceMathVerify.errorKind(1), .invalidInput)
        XCTAssertFalse(RiceMathVerify.errorKindName(1).isEmpty)
    }
}
