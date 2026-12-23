package com.ricemath.sections;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A rejected calculation, with a copy of every C error-detail field. */
public final class SectionsException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Native error category. */
    public enum Kind {
        /** Successful status (used only by the decoder). */ OK,
        /** Invalid argument. */ INVALID_INPUT,
        /** Fewer than three vertices. */ TOO_FEW_VERTICES,
        /** Zero or negative total area. */ ZERO_AREA,
        /** A result cannot be represented. */ OUT_OF_RANGE,
        /** Missing native pointer. */ NULL_POINTER,
        /** A native panic was caught. */ PANIC,
        /** Unrecognized error. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** A correlation matrix is not valid. */ BAD_CORRELATION,
        /** An output of an uncertain call is unavailable. */ UNAVAILABLE;
        static Kind fromCode(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }
    /** The error kind. */ public final Kind kind;
    /** Encoded C code, for diagnostics. */ public final int code;
    /** Presence bits: 1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue. */ public final int set;
    /** Expected unsigned count, in raw long bits. */ public final long expected;
    /** Found unsigned count, in raw long bits. */ public final long found;
    /** Unsigned index, in raw long bits. */ public final long index;
    /** Expected numeric value. */ public final double expectedValue;
    /** Found numeric value. */ public final double foundValue;
    /** Core argument or result name. */ public final String field;
    /** Explanation from the core. */ public final String reason;

    SectionsException(MemorySegment detail) {
        super(Kind.fromCode(detail.get(ValueLayout.JAVA_INT, 0)) + ": "
                + detail.getString(48) + ": " + detail.getString(80));
        code = detail.get(ValueLayout.JAVA_INT, 0);
        kind = Kind.fromCode(code);
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }

    SectionsException(Kind kind, String field, String reason) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        this.code = kind.ordinal();
        this.set = 0;
        this.expected = 0;
        this.found = 0;
        this.index = 0;
        this.expectedValue = 0;
        this.foundValue = 0;
        this.field = field;
        this.reason = reason;
    }
    /** Get the zero-based C argument position, including C output arguments.
     * @return argument position, or -1 if none applies
     */
    public int argumentPosition() { return (code >>> 8) - 1; }
}
