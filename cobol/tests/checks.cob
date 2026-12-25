*> Rejected input, and the functions that the result rows do not reach.
IDENTIFICATION DIVISION.
PROGRAM-ID. checks.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-status.cpy".
COPY "ricemath-types.cpy".
01 rc                  BINARY-LONG.
01 rc-first            BINARY-LONG.
01 failures            BINARY-LONG VALUE 0.
01 label-text          PIC X(40).
01 txt                 PIC X(64).
01 d                   COMP-2.
01 i32                 BINARY-LONG.
01 len                 BINARY-C-LONG UNSIGNED.
01 cap                 BINARY-C-LONG UNSIGNED.
01 bins                BINARY-C-LONG UNSIGNED.
01 ulps                BINARY-DOUBLE UNSIGNED.
01 is-present          BINARY-LONG VALUE 1.
01 comma-char          BINARY-LONG UNSIGNED VALUE 44.
01 n                   BINARY-C-LONG UNSIGNED.
01 columns-first       BINARY-C-LONG UNSIGNED.
01 text-ptr            USAGE POINTER.
01 file-buffer         PIC X(64).
01 c-text              PIC X(32) BASED.
01 hi                  BINARY-LONG.
01 hlen                BINARY-C-LONG UNSIGNED.
01 hnum                BINARY-DOUBLE UNSIGNED.
01 hden                BINARY-DOUBLE UNSIGNED.
01 tot                 BINARY-DOUBLE UNSIGNED.
PROCEDURE DIVISION.
*> Rejected input gives a status; the program goes on.
  MOVE "zzz" TO txt
  MOVE 3 TO len
  CALL "rm_verify_parse_f64" USING BY REFERENCE txt BY VALUE len
      BY REFERENCE d RM-ERROR-DETAIL RETURNING rc
  MOVE "parse_f64 rejects text" TO label-text
  IF rc = 0 PERFORM fail END-IF
  MOVE 0 TO bins
  MOVE 1 TO ulps
  CALL "rm_verify_error_bin" USING BY VALUE bins ulps is-present
      BY REFERENCE n RM-ERROR-DETAIL RETURNING rc
  MOVE "error_bin rejects zero bins" TO label-text
  IF FUNCTION MOD(rc, 256) NOT = RM-VERIFY-INVALID-INPUT PERFORM fail END-IF
  CALL "rm_verify_parse_f64" USING BY REFERENCE txt BY VALUE len
      BY REFERENCE OMITTED RM-ERROR-DETAIL RETURNING rc
  MOVE "null output pointer" TO label-text
  IF FUNCTION MOD(rc, 256) NOT = RM-VERIFY-NULL-POINTER PERFORM fail END-IF
  MOVE rc TO rc-first
  CALL "rm_verify_error_kind" USING BY VALUE rc-first RETURNING i32
  MOVE "error_kind" TO label-text
  IF i32 NOT = RM-VERIFY-NULL-POINTER PERFORM fail END-IF
  CALL "rm_verify_error_kind_name" USING BY VALUE rc-first RETURNING text-ptr
  SET ADDRESS OF c-text TO text-ptr
  MOVE "error_kind_name" TO label-text
  IF c-text(1:1) = X"00" PERFORM fail END-IF
  CALL "rm_verify_version" RETURNING text-ptr
  SET ADDRESS OF c-text TO text-ptr
  MOVE "version" TO label-text
  IF c-text(1:1) IS NOT NUMERIC PERFORM fail END-IF

*> The _f32 names with the same arguments as the double names.
  MOVE "a,b" TO txt
  MOVE 1024 TO cap
  CALL "rm_verify_list_f32" USING BY REFERENCE txt BY VALUE len comma-char
      BY REFERENCE RM-TEXT-LIST BY VALUE cap BY REFERENCE n RM-ERROR-DETAIL RETURNING rc
  MOVE "list_f32" TO label-text
  IF rc NOT = 0 OR n NOT = 2 OR RM-TEXT-LEN(1) NOT = 1 PERFORM fail END-IF
  MOVE "NoValue" TO txt
  MOVE 7 TO len
  CALL "rm_verify_parse_expect_f32" USING BY REFERENCE txt BY VALUE len
      BY REFERENCE RM-EXPECT RM-ERROR-DETAIL RETURNING rc
  MOVE "parse_expect_f32" TO label-text
  IF rc NOT = 0 OR RM-EXPECT-KIND NOT = 1 PERFORM fail END-IF
  MOVE X"6109620A3109320A" TO txt
  MOVE 8 TO len
  CALL "rm_verify_parse_table" USING BY REFERENCE txt BY VALUE len
      BY REFERENCE RM-TABLE RM-ERROR-DETAIL RETURNING rc
  MOVE RM-TABLE-COLUMNS TO columns-first
  MOVE rc TO rc-first
  INITIALIZE RM-TABLE
  CALL "rm_verify_parse_table_f32" USING BY REFERENCE txt BY VALUE len
      BY REFERENCE RM-TABLE RM-ERROR-DETAIL RETURNING rc
  MOVE "parse_table_f32" TO label-text
  IF rc NOT = rc-first OR RM-TABLE-COLUMNS NOT = columns-first PERFORM fail END-IF
  MOVE "cobol/copy/ricemath-status.cpy" TO txt
  MOVE 30 TO len
  MOVE 2 TO cap
  CALL "rm_verify_read_file_f32" USING BY REFERENCE txt BY VALUE len
      BY REFERENCE file-buffer BY VALUE cap BY REFERENCE n RM-ERROR-DETAIL RETURNING rc
  MOVE "read_file_f32 small buffer" TO label-text
  IF rc = 0 PERFORM fail END-IF
  MOVE 0 TO RM-AXIS-KIND
  MOVE 0 TO RM-AXIS-LO
  MOVE 4 TO RM-AXIS-HI
  MOVE 1.5 TO d
  MOVE 4 TO bins
  CALL "rm_verify_x_bin_f32" USING BY REFERENCE RM-AXIS BY VALUE bins d
      BY REFERENCE RM-X-BIN RM-ERROR-DETAIL RETURNING rc
  MOVE "x_bin_f32" TO label-text
  IF rc NOT = 0 OR RM-XBIN-KIND NOT = 0 OR RM-XBIN-INDEX NOT = 1 PERFORM fail END-IF
  MOVE 8 TO bins
  MOVE 0 TO ulps
  CALL "rm_verify_error_bin_f32" USING BY VALUE bins ulps is-present
      BY REFERENCE n RM-ERROR-DETAIL RETURNING rc
  MOVE "error_bin_f32" TO label-text
  IF rc NOT = 0 OR n NOT = 0 PERFORM fail END-IF

*> The histogram calls: counts agree with the case list; invalid input gives a status.
  MOVE 0 TO RM-AXIS-KIND
  MOVE 0 TO RM-AXIS-LO
  MOVE 4 TO RM-AXIS-HI
  PERFORM VARYING hi FROM 1 BY 1 UNTIL hi > 4
    COMPUTE RM-HCASE-X(hi) = hi - 0.5
    COMPUTE RM-HCASE-ULPS(hi) = hi - 1
    MOVE 1 TO RM-HCASE-PRESENT(hi)
  END-PERFORM
  MOVE 4 TO hlen
  CALL "rm_verify_histogram_total" USING BY REFERENCE RM-AXIS
      BY REFERENCE RM-HIST-CASES BY VALUE hlen
      BY REFERENCE tot RM-ERROR-DETAIL RETURNING rc
  MOVE "histogram_total" TO label-text
  IF rc NOT = 0 OR tot NOT = 4 PERFORM fail END-IF
  CALL "rm_verify_histogram_total_f32" USING BY REFERENCE RM-AXIS
      BY REFERENCE RM-HIST-CASES BY VALUE hlen
      BY REFERENCE tot RM-ERROR-DETAIL RETURNING rc
  MOVE "histogram_total_f32" TO label-text
  IF rc NOT = 0 OR tot NOT = 4 PERFORM fail END-IF
  CALL "rm_verify_merge_histograms" USING BY REFERENCE RM-AXIS
      BY REFERENCE RM-HIST-CASES BY VALUE hlen
      BY REFERENCE RM-AXIS BY REFERENCE RM-HIST-CASES BY VALUE hlen
      BY REFERENCE RM-HIST-OUT RM-ERROR-DETAIL RETURNING rc
  MOVE 0 TO tot
  PERFORM VARYING hi FROM 1 BY 1 UNTIL hi > 32
    ADD RM-HIST-CELL(hi) TO tot
  END-PERFORM
  MOVE "merge_histograms" TO label-text
  IF rc NOT = 0 OR tot NOT = 8 PERFORM fail END-IF
  MOVE 1 TO hnum
  MOVE 2 TO hden
  CALL "rm_verify_error_quantile" USING BY REFERENCE RM-AXIS
      BY REFERENCE RM-HIST-CASES BY VALUE hlen hnum hden
      BY REFERENCE RM-TIER RM-ERROR-DETAIL RETURNING rc
  MOVE "error_quantile" TO label-text
  IF rc NOT = 0 PERFORM fail END-IF
  MOVE 0 TO hden
  CALL "rm_verify_error_quantile_f32" USING BY REFERENCE RM-AXIS
      BY REFERENCE RM-HIST-CASES BY VALUE hlen hnum hden
      BY REFERENCE RM-TIER RM-ERROR-DETAIL RETURNING rc
  MOVE "error_quantile_f32 rejects zero denominator" TO label-text
  IF FUNCTION MOD(rc, 256) NOT = RM-VERIFY-INVALID-INPUT PERFORM fail END-IF

  DISPLAY "checks: " failures " failed"
  IF failures = 0
    MOVE 0 TO RETURN-CODE
  ELSE
    MOVE 1 TO RETURN-CODE
  END-IF
  STOP RUN.
fail.
  ADD 1 TO failures
  DISPLAY "failed: " FUNCTION TRIM(label-text) " status " rc.
END PROGRAM checks.
