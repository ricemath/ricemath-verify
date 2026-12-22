package com.ricemath.verify;

/** Plain Java checks for the C binding. */
public final class BindingTest {
    private BindingTest() {}
    /** Run all checks.
     * @param args unused
     */
    public static void main(String[] args) throws Exception {
        if (Verify.absError(1.0, 1.5) != 0.5) throw new AssertionError("absolute error");
        try {
            Verify.relError(0.0, 1.0);
            throw new AssertionError("missing exception");
        } catch (VerifyException e) {
            if (e.kind() != VerifyException.Kind.INVALID_INPUT || !e.field().equals("expected"))
                throw new AssertionError(e);
        }
        System.out.println("Java binding tests passed");
    }
}
