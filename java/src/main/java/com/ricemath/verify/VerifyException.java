package com.ricemath.verify;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** A C failure with copied caller-owned error detail. Numeric presence bits retain C meaning. */
public final class VerifyException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** The error kind encoded by the C library.
     */
    public enum Kind {
    /** Ok.
     */
        OK,
    /** Invalid input.
     */
        INVALID_INPUT,
    /** No value.
     */
        NO_VALUE,
    /** Format.
     */
        FORMAT,
    /** Io.
     */
        IO,
    /** Null pointer.
     */
        NULL_POINTER,
    /** Panic.
     */
        PANIC,
    /** Unknown error.
     */
        UNKNOWN_ERROR,
    }
    /** Copied C detail: kind. */
    private final Kind kind;
    /** Copied C detail: code. */
    private final int code;
    /** Copied C detail: set. */
    private final int set;
    /** Copied C detail: expected. */
    private final long expected;
    /** Copied C detail: found. */
    private final long found;
    /** Copied C detail: index. */
    private final long index;
    /** Copied C detail: expectedValue. */
    private final double expectedValue;
    /** Copied C detail: foundValue. */
    private final double foundValue;
    /** Copied C detail: field. */
    private final String field;
    /** Copied C detail: reason. */
    private final String reason;
    VerifyException(MemorySegment d) {
        super(Kind.values()[Math.min(d.get(JAVA_INT, 0) & 255, 7)] + ": "
            + d.getString(48) + ": " + d.getString(80));
        code = d.get(JAVA_INT, 0);
        kind = Kind.values()[Math.min(code & 255, 7)];
        set = d.get(JAVA_INT, 4);
        expected = d.get(JAVA_LONG, 8); found = d.get(JAVA_LONG, 16);
        index = d.get(JAVA_LONG, 24);
        expectedValue = d.get(JAVA_DOUBLE, 32); foundValue = d.get(JAVA_DOUBLE, 40);
        field = d.getString(48); reason = d.getString(80);
    }
    /** Read the C detail kind.
     * @return the copied kind
     */
    public Kind kind() { return kind; }
    /** Read the C detail code.
     * @return the copied code
     */
    public int code() { return code; }
    /** Read the C detail set.
     * @return the copied set
     */
    public int set() { return set; }
    /** Read the C detail expected.
     * @return the copied expected
     */
    public long expected() { return expected; }
    /** Read the C detail found.
     * @return the copied found
     */
    public long found() { return found; }
    /** Read the C detail index.
     * @return the copied index
     */
    public long index() { return index; }
    /** Read the C detail expectedValue.
     * @return the copied expectedValue
     */
    public double expectedValue() { return expectedValue; }
    /** Read the C detail foundValue.
     * @return the copied foundValue
     */
    public double foundValue() { return foundValue; }
    /** Read the C detail field.
     * @return the copied field
     */
    public String field() { return field; }
    /** Read the C detail reason.
     * @return the copied reason
     */
    public String reason() { return reason; }
}
