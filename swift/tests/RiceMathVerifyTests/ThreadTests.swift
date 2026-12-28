import Dispatch
import XCTest
import RiceMathVerify

final class ThreadTests: XCTestCase {
    func testFourThreadsCallTheLibrary() {
        final class Box: @unchecked Sendable {
            var failures: [String] = []
            let lock = NSLock()
            func add(_ text: String) {
                lock.lock()
                failures.append(text)
                lock.unlock()
            }
        }
        let box = Box()
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            do {
                let value = try RiceMathVerify.absError(expected: 1.0, got: 1.5)
                if value != 0.5 { box.add("thread \(index) absolute \(value)") }
                let steps = try RiceMathVerify.ulpDistance(1.0, 1.0.nextUp)
                if steps != 1 { box.add("thread \(index) steps \(String(describing: steps))") }
                let match = try RiceMathVerify.classMatch(expected: 1.0, got: 1.0)
                if !match { box.add("thread \(index) class") }
            } catch {
                box.add("thread \(index) \(error)")
            }
        }
        XCTAssertTrue(box.failures.isEmpty, box.failures.joined(separator: "; "))
    }
}
