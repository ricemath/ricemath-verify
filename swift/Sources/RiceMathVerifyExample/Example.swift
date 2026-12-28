import RiceMathVerify

let absolute = try RiceMathVerify.absError(expected: 1.0, got: 1.5)
print("absolute error: \(absolute)")
let steps = try RiceMathVerify.ulpDistance(1.0, 1.0.nextUp)
print("ULP steps: \(steps!)")
do {
    _ = try RiceMathVerify.relError(expected: 0.0, got: 1.0)
} catch let error as VerifyError {
    print("\(error.kind.name): \(error.field)")
}
