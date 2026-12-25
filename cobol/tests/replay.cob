*> Replays the result rows of the C library (made from the fixtures of
*> the repository) through the COBOL binding and compares every bit.
*> Usage: replay RESULTS-FILE
IDENTIFICATION DIVISION.
PROGRAM-ID. replay.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-status.cpy".
COPY "ricemath-types.cpy".
COPY "ricemath-float.cpy".
01 path                PIC X(512).
01 ty                  PIC X(3).
01 fn                  BINARY-LONG.
01 row-id              PIC X(32).
01 want-status         BINARY-LONG.
01 want-field          PIC X(32).
01 got-field           PIC X(32).
01 more                BINARY-LONG.
01 rc                  BINARY-LONG.
01 nargs               BINARY-C-LONG UNSIGNED.
01 nwant               BINARY-C-LONG UNSIGNED.
01 nout                BINARY-C-LONG UNSIGNED.
01 rows-run            BINARY-LONG VALUE 0.
01 rows-bad            BINARY-LONG VALUE 0.
01 rows-skipped        BINARY-LONG VALUE 0.
01 args-area.
   05 a                COMP-2 OCCURS 20000.
01 want-area.
   05 w                COMP-2 OCCURS 1000000.
01 out-area.
   05 o                COMP-2 OCCURS 1000000.
01 f1-area.
   05 f1               COMP-1 OCCURS 20000.
01 f2-area.
   05 f2               COMP-1 OCCURS 20000.
01 f32out              COMP-1.
01 i32                 BINARY-LONG.
01 is-present             BINARY-LONG.
01 separator           BINARY-LONG UNSIGNED.
01 u64                 BINARY-DOUBLE UNSIGNED.
01 u64-bits REDEFINES u64 COMP-2.
01 n8                  BINARY-C-LONG UNSIGNED.
01 len1                BINARY-C-LONG UNSIGNED.
01 len2                BINARY-C-LONG UNSIGNED.
01 second              BINARY-C-LONG UNSIGNED.
01 one-count           BINARY-C-LONG UNSIGNED VALUE 1.
01 first-slot          BINARY-C-LONG UNSIGNED.
01 base                BINARY-C-LONG UNSIGNED.
01 slot                BINARY-C-LONG UNSIGNED.
01 t                   BINARY-C-LONG UNSIGNED.
01 k                   BINARY-C-LONG UNSIGNED.
01 u64-value           COMP-2.
01 u64-value-bits REDEFINES u64-value BINARY-DOUBLE UNSIGNED.
01 tlen                BINARY-C-LONG UNSIGNED.
01 txt                 PIC X(20000).
01 count1              BINARY-C-LONG UNSIGNED.
01 data-ptr            USAGE POINTER.
01 file-capacity       BINARY-C-LONG UNSIGNED VALUE 1000000.
01 file-buffer         PIC X(1000000).
01 list-capacity       BINARY-C-LONG UNSIGNED VALUE 1024.
01 writer              USAGE PROCEDURE-POINTER.
01 sink.
   05 sink-len         BINARY-C-LONG UNSIGNED.
   05 sink-data        PIC X(100000).
01 many-tiers.
   05 many OCCURS 64.
      10 many-kind     BINARY-LONG.
      10 FILLER        PIC X(4).
      10 many-abs      COMP-2.
      10 many-rel      COMP-2.
      10 many-ulps     BINARY-DOUBLE UNSIGNED.
01 many-tiers-f32.
   05 manyf OCCURS 64.
      10 manyf-kind    BINARY-LONG.
      10 manyf-abs     COMP-1.
      10 manyf-rel     COMP-1.
      10 FILLER        PIC X(4).
      10 manyf-ulps    BINARY-DOUBLE UNSIGNED.
01 cases.
   05 c64 OCCURS 1000.
      10 c-index       BINARY-C-LONG UNSIGNED.
      10 c-input       COMP-2.
      10 c-expected    COMP-2.
      10 c-got         COMP-2.
01 cases-f32.
   05 c32 OCCURS 1000.
      10 cf-index      BINARY-C-LONG UNSIGNED.
      10 cf-input      COMP-2.
      10 cf-expected   COMP-1.
      10 cf-got        COMP-1.
01 axis2.
   05 axis2-kind       BINARY-LONG.
   05 FILLER           PIC X(4).
   05 axis2-lo         COMP-2.
   05 axis2-hi         COMP-2.
01 hcases2.
   05 hc2 OCCURS 64.
      10 hc2-x         COMP-2.
      10 hc2-ulps      BINARY-DOUBLE UNSIGNED.
      10 hc2-present   BINARY-LONG.
      10 FILLER        PIC X(4).
01 qnum                BINARY-DOUBLE UNSIGNED.
01 qden                BINARY-DOUBLE UNSIGNED.
PROCEDURE DIVISION.
main-line.
  ACCEPT path FROM COMMAND-LINE
  STRING FUNCTION TRIM(path) X"00" DELIMITED BY SIZE INTO path
  SET writer TO ENTRY "sink-writer"
  PERFORM next-row
  PERFORM UNTIL more NOT = 1
    PERFORM run-row
    PERFORM next-row
  END-PERFORM
  DISPLAY "replay: " rows-run " rows, " rows-bad " bad, " rows-skipped " without a C function"
  IF more NOT = 0 OR rows-bad NOT = 0 OR rows-run < 5000
    MOVE 1 TO RETURN-CODE
  ELSE
    MOVE 0 TO RETURN-CODE
  END-IF
  STOP RUN.
next-row.
  CALL "t_next" USING path ty fn row-id a(1) nargs w(1) nwant want-status want-field RETURNING more.
run-row.
  ADD 1 TO rows-run
  MOVE 0 TO nout rc sink-len
  INITIALIZE RM-ERROR-DETAIL
  EVALUATE fn
  COPY "dispatch.cpy".
  WHEN OTHER
    MOVE -1 TO rc
  END-EVALUATE
  IF rc NOT = 0
    MOVE 0 TO nout
  END-IF
  MOVE SPACES TO got-field
  UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO got-field
*> The kind and the argument name must agree. The position of the
*> parameter in the status differs between C functions.
  IF FUNCTION MOD(rc, 256) NOT = FUNCTION MOD(want-status, 256)
     OR nout NOT = nwant
     OR got-field NOT = want-field
    PERFORM bad-row
  ELSE
    IF nout > 0
      IF out-area(1:nout * 8) NOT = want-area(1:nout * 8)
        PERFORM bad-row
      END-IF
    END-IF
  END-IF.
bad-row.
  ADD 1 TO rows-bad
  IF rows-bad < 20
    DISPLAY "bad: " FUNCTION TRIM(row-id) " fn " fn " " ty " status " rc " want " want-status " values " nout " want " nwant
  END-IF.
narrow-two.
  CALL "t_narrow" USING a(1) RM-F32-A one-count
  CALL "t_narrow" USING a(2) RM-F32-B one-count.
take-text.
  COMPUTE tlen = nargs - first-slot + 1
  IF tlen > 0
    CALL "t_tobytes" USING a(first-slot) txt tlen
  END-IF.
take-pair.
  CALL "t_int" USING a(1) len1
  COMPUTE len2 = nargs - len1 - 1
  COMPUTE second = len1 + 2
  CALL "t_narrow" USING a(2) f1(1) len1
  CALL "t_narrow" USING a(second) f2(1) len2.
*> A tier is four slots from first-slot: kind, abs, rel, ulps (bits).
take-tier.
  CALL "t_int" USING a(first-slot) n8
  MOVE n8 TO RM-TOL-KIND(t) RM-TOLF-KIND(t)
  MOVE a(first-slot + 1)(1:8) TO RM-TOL-ABS(t)(1:8)
  MOVE a(first-slot + 2)(1:8) TO RM-TOL-REL(t)(1:8)
  CALL "t_narrow" USING a(first-slot + 1) RM-TOLF-ABS(t) one-count
  CALL "t_narrow" USING a(first-slot + 2) RM-TOLF-REL(t) one-count
  MOVE a(first-slot + 3)(1:8) TO u64-value(1:8)
  MOVE u64-value-bits TO RM-TOL-ULPS(t) RM-TOLF-ULPS(t).
take-tiers.
  MOVE 0 TO len1
  PERFORM VARYING slot FROM 3 BY 4 UNTIL slot > nargs
    ADD 1 TO len1
    MOVE slot TO first-slot
    MOVE 1 TO t
    PERFORM take-tier
    MOVE RM-TOL(1) TO many(len1)
    MOVE RM-TOLF(1) TO manyf(len1)
  END-PERFORM.
*> Three tiers, the axis (kind, lo, hi), then cases of four slots.
take-score.
  PERFORM VARYING t FROM 1 BY 1 UNTIL t > 3
    COMPUTE first-slot = base + (t - 1) * 4 + 1
    PERFORM take-tier
    MOVE RM-TOL(t) TO RM-SCORE-TIER(t)
    MOVE RM-TOLF(t) TO RM-SCOREF-TIER(t)
  END-PERFORM
  CALL "t_int" USING a(base + 13) n8
  MOVE n8 TO RM-SCORE-AXIS RM-SCOREF-AXIS
  MOVE a(base + 14)(1:8) TO RM-SCORE-LO(1:8) RM-SCOREF-LO(1:8)
  MOVE a(base + 15)(1:8) TO RM-SCORE-HI(1:8) RM-SCOREF-HI(1:8)
  MOVE 0 TO k
  COMPUTE first-slot = base + 16
  PERFORM VARYING slot FROM first-slot BY 4 UNTIL slot > nargs
    ADD 1 TO k
    CALL "t_int" USING a(slot) c-index(k)
    MOVE c-index(k) TO cf-index(k)
    MOVE a(slot + 1)(1:8) TO c-input(k)(1:8) cf-input(k)(1:8)
    MOVE a(slot + 2)(1:8) TO c-expected(k)(1:8)
    MOVE a(slot + 3)(1:8) TO c-got(k)(1:8)
    CALL "t_narrow" USING a(slot + 2) cf-expected(k) one-count
    CALL "t_narrow" USING a(slot + 3) cf-got(k) one-count
  END-PERFORM
  SET RM-SCORE-CASES TO ADDRESS OF cases
  SET RM-SCOREF-CASES TO ADDRESS OF cases-f32
  MOVE k TO RM-SCORE-LEN RM-SCOREF-LEN.
out-i32.
  MOVE i32 TO n8
  CALL "t_num" USING n8 o(1)
  MOVE 1 TO nout.
out-f32.
  CALL "t_widen" USING f32out o(1) one-count
  MOVE 1 TO nout.
out-count.
  CALL "t_num" USING count1 o(1)
  MOVE 1 TO nout.
out-ulpmax.
  MOVE RM-ULPMAX-VALUE(1:8) TO o(1)(1:8)
  CALL "t_num" USING RM-ULPMAX-INDEX o(2)
  MOVE 2 TO nout.
out-growth.
  MOVE RM-GROWTH-EXPONENT(1:8) TO o(1)(1:8)
  MOVE RM-GROWTH-INTERCEPT(1:8) TO o(2)(1:8)
  MOVE 2 TO nout.
out-growthf.
  CALL "t_widen" USING RM-GROWTHF-EXPONENT o(1) one-count
  CALL "t_widen" USING RM-GROWTHF-INTERCEPT o(2) one-count
  MOVE 2 TO nout.
out-absmax.
  MOVE RM-ABSMAX-VALUE(1:8) TO o(1)(1:8)
  CALL "t_num" USING RM-ABSMAX-INDEX o(2)
  MOVE 2 TO nout.
out-absmaxf.
  CALL "t_widen" USING RM-ABSMAXF-VALUE o(1) one-count
  CALL "t_num" USING RM-ABSMAXF-INDEX o(2)
  MOVE 2 TO nout.
out-distmax.
  MOVE RM-DISTMAX-VALUE TO u64
  MOVE u64-bits(1:8) TO o(1)(1:8)
  CALL "t_num" USING RM-DISTMAX-INDEX o(2)
  MOVE 2 TO nout.
out-table.
  CALL "t_num" USING RM-TABLE-COLUMNS o(1)
  CALL "t_num" USING RM-TABLE-HEADER o(2)
  CALL "t_num" USING RM-TABLE-RECORDS o(3)
  MOVE 3 TO nout.
out-tier.
  CALL "t_num" USING RM-TIER-VALUE o(1)
  MOVE RM-TIER-PRESENT TO n8
  CALL "t_num" USING n8 o(2)
  MOVE 2 TO nout.
out-sink.
  IF sink-len > 0
    SET data-ptr TO ADDRESS OF sink-data
    CALL "t_frombytes" USING data-ptr o(1) sink-len
  END-IF
  MOVE sink-len TO nout
  IF rc = 0 AND count1 NOT = sink-len
    MOVE -1 TO rc
  END-IF.
out-list.
  IF rc = 0
    PERFORM VARYING k FROM 1 BY 1 UNTIL k > count1
      ADD 1 TO nout
      CALL "t_num" USING RM-TEXT-LEN(k) o(nout)
      IF RM-TEXT-LEN(k) > 0
        CALL "t_frombytes" USING RM-TEXT-DATA(k) o(nout + 1) RM-TEXT-LEN(k)
        ADD RM-TEXT-LEN(k) TO nout
      END-IF
    END-PERFORM
  END-IF.
out-expect.
  MOVE RM-EXPECT-KIND TO n8
  CALL "t_num" USING n8 o(1)
  MOVE 1 TO nout
  IF rc = 0 AND RM-EXPECT-KIND = 2 AND RM-EXPECT-NAME-LEN > 0
    CALL "t_frombytes" USING RM-EXPECT-NAME-DATA o(2) RM-EXPECT-NAME-LEN
    ADD RM-EXPECT-NAME-LEN TO nout
  END-IF
  IF rc = 0 AND RM-EXPECT-KIND = 3
    CALL "t_num" USING RM-EXPECT-LINE o(2)
    MOVE 2 TO nout
  END-IF.
out-xbin.
  MOVE RM-XBIN-KIND TO n8
  CALL "t_num" USING n8 o(1)
  CALL "t_num" USING RM-XBIN-INDEX o(2)
  MOVE 2 TO nout.
take-hist1.
  CALL "t_int" USING a(first-slot) n8
  MOVE n8 TO RM-AXIS-KIND
  MOVE a(first-slot + 1)(1:8) TO RM-AXIS-LO(1:8)
  MOVE a(first-slot + 2)(1:8) TO RM-AXIS-HI(1:8)
  CALL "t_int" USING a(first-slot + 3) len1
  COMPUTE slot = first-slot + 4
  PERFORM VARYING k FROM 1 BY 1 UNTIL k > len1
    MOVE a(slot)(1:8) TO RM-HCASE-X(k)(1:8)
    MOVE a(slot + 1)(1:8) TO u64-value(1:8)
    MOVE u64-value-bits TO RM-HCASE-ULPS(k)
    CALL "t_int" USING a(slot + 2) n8
    MOVE n8 TO RM-HCASE-PRESENT(k)
    ADD 3 TO slot
  END-PERFORM
  MOVE slot TO first-slot.
take-hist2.
  CALL "t_int" USING a(first-slot) n8
  MOVE n8 TO axis2-kind
  MOVE a(first-slot + 1)(1:8) TO axis2-lo(1:8)
  MOVE a(first-slot + 2)(1:8) TO axis2-hi(1:8)
  CALL "t_int" USING a(first-slot + 3) len2
  COMPUTE slot = first-slot + 4
  PERFORM VARYING k FROM 1 BY 1 UNTIL k > len2
    MOVE a(slot)(1:8) TO hc2-x(k)(1:8)
    MOVE a(slot + 1)(1:8) TO u64-value(1:8)
    MOVE u64-value-bits TO hc2-ulps(k)
    CALL "t_int" USING a(slot + 2) n8
    MOVE n8 TO hc2-present(k)
    ADD 3 TO slot
  END-PERFORM.
out-hist-cells.
  PERFORM VARYING k FROM 1 BY 1 UNTIL k > 32
    MOVE RM-HIST-CELL(k) TO u64
    MOVE u64-bits(1:8) TO o(k)(1:8)
  END-PERFORM
  MOVE 32 TO nout.
out-u64.
  MOVE u64-bits(1:8) TO o(1)(1:8)
  MOVE 1 TO nout.
END PROGRAM replay.

*> The writer callback of the C library (RmVerifyWriter): 0 is success.
IDENTIFICATION DIVISION.
PROGRAM-ID. sink-writer.
DATA DIVISION.
LINKAGE SECTION.
01 sink.
   05 sink-len         BINARY-C-LONG UNSIGNED.
   05 sink-data        PIC X(100000).
01 chunk               PIC X(100000).
01 len                 BINARY-C-LONG UNSIGNED.
PROCEDURE DIVISION USING sink chunk BY VALUE len.
  IF len > 0
    IF sink-len + len > 100000
      MOVE 1 TO RETURN-CODE
      GOBACK
    END-IF
    MOVE chunk(1:len) TO sink-data(sink-len + 1:len)
    ADD len TO sink-len
  END-IF
  MOVE 0 TO RETURN-CODE
  GOBACK.
END PROGRAM sink-writer.
