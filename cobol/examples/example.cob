IDENTIFICATION DIVISION.
PROGRAM-ID. example.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-status.cpy".
COPY "ricemath-types.cpy".
01 expected-values.
   05 expected-value    COMP-2 OCCURS 3.
01 got-values.
   05 got-value         COMP-2 OCCURS 3.
01 n                    BINARY-C-LONG UNSIGNED VALUE 3.
01 short-n              BINARY-C-LONG UNSIGNED VALUE 2.
01 result               COMP-2.
01 status-code          BINARY-LONG.
01 shown                PIC -9.999999.
01 argument-name        PIC X(32).
PROCEDURE DIVISION.
  MOVE 1 TO expected-value(1) got-value(1)
  MOVE 2 TO expected-value(2) got-value(2)
  MOVE 4 TO expected-value(3)
  MOVE 3 TO got-value(3)
  CALL "rm_verify_rel_max_error" USING
      BY REFERENCE expected-value(1) BY VALUE n
      BY REFERENCE got-value(1) BY VALUE n
      BY REFERENCE result RM-ERROR-DETAIL
      RETURNING status-code
  MOVE result TO shown
  DISPLAY "relative max error: " shown

*> Two lists of different length are rejected. The program goes on.
  CALL "rm_verify_rel_max_error" USING
      BY REFERENCE expected-value(1) BY VALUE n
      BY REFERENCE got-value(1) BY VALUE short-n
      BY REFERENCE result RM-ERROR-DETAIL
      RETURNING status-code
  IF status-code NOT = RM-VERIFY-OK
    MOVE SPACES TO argument-name
    UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO argument-name
    IF FUNCTION MOD(status-code, 256) = RM-VERIFY-INVALID-INPUT
      DISPLAY "invalid input, argument: " FUNCTION TRIM(argument-name)
    END-IF
  END-IF
  MOVE 0 TO RETURN-CODE
  STOP RUN.
