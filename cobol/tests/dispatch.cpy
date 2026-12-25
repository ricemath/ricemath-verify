  WHEN 1
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_class_match_f32" USING BY VALUE RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE i32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_class_match" USING BY VALUE a(1) a(2) BY REFERENCE i32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-i32
  WHEN 2
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_abs_error_f32" USING BY VALUE RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_abs_error" USING BY VALUE a(1) a(2) BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 3
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_rel_error_f32" USING BY VALUE RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_rel_error" USING BY VALUE a(1) a(2) BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 14
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_min_abs_f32" USING BY VALUE RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_min_abs" USING BY VALUE a(1) a(2) BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 15
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_min_rel_f32" USING BY VALUE RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_min_rel" USING BY VALUE a(1) a(2) BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 0
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_class_f32" USING BY VALUE RM-F32-PASS-A BY REFERENCE i32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_class" USING BY VALUE a(1) BY REFERENCE i32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-i32
  WHEN 4
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_ulp_distance_f32" USING BY VALUE RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE u64 is-present BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_ulp_distance" USING BY VALUE a(1) a(2) BY REFERENCE u64 is-present BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    MOVE u64-bits(1:8) TO o(1)(1:8)
    MOVE is-present TO n8
    CALL "t_num" USING n8 o(2)
    MOVE 2 TO nout
  WHEN 5
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_ulp_size_f32" USING BY VALUE RM-F32-PASS-A BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_ulp_size" USING BY VALUE a(1) BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 6
    MOVE 1 TO first-slot
    PERFORM take-text
    CALL "rm_verify_parse_f64" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE o(1) RM-ERROR-DETAIL RETURNING rc
    MOVE 1 TO nout
  WHEN 28
    MOVE 1 TO first-slot
    PERFORM take-text
    CALL "rm_verify_parse_f32" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE f32out RM-ERROR-DETAIL RETURNING rc
    PERFORM out-f32
  WHEN 7
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_ulp_error_f32" USING BY VALUE a(1) RM-F32-PASS-B BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_ulp_error" USING BY VALUE a(1) a(2) BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    MOVE 1 TO nout
  WHEN 8
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_signed_ulp_error_f32" USING BY VALUE a(1) RM-F32-PASS-B BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_signed_ulp_error" USING BY VALUE a(1) a(2) BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    MOVE 1 TO nout
  WHEN 9
    PERFORM take-pair
    IF ty = "f32"
      CALL "rm_verify_max_ulp_error_f32" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE f2(1) BY VALUE len2 BY REFERENCE RM-ULP-MAXIMUM BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-ulpmax
    ELSE
      CALL "rm_verify_max_ulp_error" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE a(second) BY VALUE len2 BY REFERENCE RM-ULP-MAXIMUM BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-ulpmax
    END-IF
  WHEN 16
    PERFORM take-pair
    IF ty = "f32"
      CALL "rm_verify_growth_fit_f32" USING BY REFERENCE f1(1) BY VALUE len1 BY REFERENCE f2(1) BY VALUE len2 BY REFERENCE RM-GROWTH-F32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-growthf
    ELSE
      CALL "rm_verify_growth_fit" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE a(second) BY VALUE len2 BY REFERENCE RM-GROWTH BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-growth
    END-IF
  WHEN 21
    PERFORM take-pair
    IF ty = "f32"
      CALL "rm_verify_rel_l2_error_f32" USING BY REFERENCE f1(1) BY VALUE len1 BY REFERENCE f2(1) BY VALUE len2 BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_rel_l2_error" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE a(second) BY VALUE len2 BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 22
    PERFORM take-pair
    IF ty = "f32"
      CALL "rm_verify_rel_max_error_f32" USING BY REFERENCE f1(1) BY VALUE len1 BY REFERENCE f2(1) BY VALUE len2 BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_rel_max_error" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE a(second) BY VALUE len2 BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 24
    PERFORM take-pair
    IF ty = "f32"
      CALL "rm_verify_rel_l1_error_f32" USING BY REFERENCE f1(1) BY VALUE len1 BY REFERENCE f2(1) BY VALUE len2 BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_rel_l1_error" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE a(second) BY VALUE len2 BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 23
    PERFORM take-pair
    IF ty = "f32"
      CALL "rm_verify_max_abs_error_f32" USING BY REFERENCE f1(1) BY VALUE len1 BY REFERENCE f2(1) BY VALUE len2 BY REFERENCE RM-ABS-MAXIMUM-F32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-absmaxf
    ELSE
      CALL "rm_verify_max_abs_error" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE a(second) BY VALUE len2 BY REFERENCE RM-ABS-MAXIMUM BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-absmax
    END-IF
  WHEN 25
    PERFORM take-pair
    IF ty = "f32"
      CALL "rm_verify_max_ulp_distance_f32" USING BY REFERENCE f1(1) BY VALUE len1 BY REFERENCE f2(1) BY VALUE len2 BY REFERENCE RM-DISTANCE-MAXIMUM BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-distmax
    ELSE
      CALL "rm_verify_max_ulp_distance" USING BY REFERENCE a(2) BY VALUE len1 BY REFERENCE a(second) BY VALUE len2 BY REFERENCE RM-DISTANCE-MAXIMUM BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-distmax
    END-IF
  WHEN 19
    CALL "t_narrow" USING a(1) f1(1) nargs
    IF ty = "f32"
      CALL "rm_verify_l2_norm_f32" USING BY REFERENCE f1(1) BY VALUE nargs BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_l2_norm" USING BY REFERENCE a(1) BY VALUE nargs BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 20
    CALL "t_narrow" USING a(1) f1(1) nargs
    IF ty = "f32"
      CALL "rm_verify_l1_norm_f32" USING BY REFERENCE f1(1) BY VALUE nargs BY REFERENCE f32out BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      PERFORM out-f32
    ELSE
      CALL "rm_verify_l1_norm" USING BY REFERENCE a(1) BY VALUE nargs BY REFERENCE o(1) BY REFERENCE RM-ERROR-DETAIL RETURNING rc
      MOVE 1 TO nout
    END-IF
  WHEN 10
    MOVE 1 TO first-slot
    PERFORM take-text
    IF ty = "f32"
      CALL "rm_verify_parse_table_f32" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE RM-TABLE BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_parse_table" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE RM-TABLE BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-table
  WHEN 11
    MOVE 1 TO first-slot
    PERFORM take-text
    IF ty = "f32"
      CALL "rm_verify_read_file_f32" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE file-buffer BY VALUE file-capacity BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_read_file" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE file-buffer BY VALUE file-capacity BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    IF rc = 0
      SET data-ptr TO ADDRESS OF file-buffer
      CALL "t_frombytes" USING data-ptr o(1) count1
      MOVE count1 TO nout
    END-IF
  WHEN 12
    MOVE 1 TO first-slot
    MOVE 1 TO t
    PERFORM take-tier
    MOVE a(5) TO a(1)
    MOVE a(6) TO a(2)
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_check_f32" USING BY REFERENCE RM-TOLF(1) BY VALUE RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE i32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_check" USING BY REFERENCE RM-TOL(1) BY VALUE a(1) a(2) BY REFERENCE i32 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-i32
  WHEN 13
    PERFORM take-tiers
    IF ty = "f32"
      PERFORM narrow-two
      CALL "rm_verify_first_passing_f32" USING BY REFERENCE many-tiers-f32 BY VALUE len1 RM-F32-PASS-A RM-F32-PASS-B BY REFERENCE RM-TIER BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_first_passing" USING BY REFERENCE many-tiers BY VALUE len1 a(1) a(2) BY REFERENCE RM-TIER BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-tier
  WHEN 17
    MOVE 0 TO base
    PERFORM take-score
    IF ty = "f32"
      CALL "rm_verify_write_summary_f32" USING BY VALUE writer BY REFERENCE sink  RM-SCORE-F32 BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_write_summary" USING BY VALUE writer BY REFERENCE sink  RM-SCORE BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-sink
  WHEN 18
    CALL "t_int" USING a(1) tlen
    CALL "t_tobytes" USING a(2) txt tlen
    COMPUTE base = tlen + 1
    PERFORM take-score
    IF ty = "f32"
      CALL "rm_verify_write_markdown_f32" USING BY VALUE writer BY REFERENCE sink txt BY VALUE tlen BY REFERENCE RM-SCORE-F32 BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_write_markdown" USING BY VALUE writer BY REFERENCE sink txt BY VALUE tlen BY REFERENCE RM-SCORE BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-sink
  WHEN 29
    PERFORM narrow-two
    CALL "rm_verify_write_repr_f64" USING BY VALUE writer BY REFERENCE sink BY VALUE a(1) BY REFERENCE count1 RM-ERROR-DETAIL RETURNING rc
    PERFORM out-sink
  WHEN 32
    PERFORM narrow-two
    CALL "rm_verify_write_repr_f32" USING BY VALUE writer BY REFERENCE sink BY VALUE RM-F32-PASS-A BY REFERENCE count1 RM-ERROR-DETAIL RETURNING rc
    PERFORM out-sink
  WHEN 26
    CALL "t_int" USING a(1) n8
    MOVE n8 TO separator
    MOVE 2 TO first-slot
    PERFORM take-text
    IF ty = "f32"
      CALL "rm_verify_list_f32" USING BY REFERENCE txt BY VALUE tlen separator BY REFERENCE RM-TEXT-LIST BY VALUE list-capacity BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_list" USING BY REFERENCE txt BY VALUE tlen separator BY REFERENCE RM-TEXT-LIST BY VALUE list-capacity BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-list
  WHEN 27
    MOVE 1 TO first-slot
    PERFORM take-text
    IF ty = "f32"
      CALL "rm_verify_parse_expect_f32" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE RM-EXPECT BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_parse_expect" USING BY REFERENCE txt BY VALUE tlen BY REFERENCE RM-EXPECT BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-expect
  WHEN 30
    CALL "t_int" USING a(1) len1
    MOVE a(2)(1:8) TO u64-bits(1:8)
    CALL "t_int" USING a(3) n8
    MOVE n8 TO is-present
    IF ty = "f32"
      CALL "rm_verify_error_bin_f32" USING BY VALUE len1 u64 is-present BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_error_bin" USING BY VALUE len1 u64 is-present BY REFERENCE count1 BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-count
  WHEN 31
    CALL "t_int" USING a(1) n8
    MOVE n8 TO RM-AXIS-KIND
    MOVE a(2)(1:8) TO RM-AXIS-LO(1:8)
    MOVE a(3)(1:8) TO RM-AXIS-HI(1:8)
    CALL "t_int" USING a(4) len1
    IF ty = "f32"
      CALL "rm_verify_x_bin_f32" USING BY REFERENCE RM-AXIS BY VALUE len1 a(5) BY REFERENCE RM-X-BIN BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_x_bin" USING BY REFERENCE RM-AXIS BY VALUE len1 a(5) BY REFERENCE RM-X-BIN BY REFERENCE RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-xbin
  WHEN 33
    MOVE 1 TO first-slot
    PERFORM take-hist1
    PERFORM take-hist2
    IF ty = "f32"
      CALL "rm_verify_merge_histograms_f32" USING BY REFERENCE RM-AXIS RM-HIST-CASES BY VALUE len1 BY REFERENCE axis2 hcases2 BY VALUE len2 BY REFERENCE RM-HIST-OUT RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_merge_histograms" USING BY REFERENCE RM-AXIS RM-HIST-CASES BY VALUE len1 BY REFERENCE axis2 hcases2 BY VALUE len2 BY REFERENCE RM-HIST-OUT RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-hist-cells
  WHEN 34
    MOVE 1 TO first-slot
    PERFORM take-hist1
    IF ty = "f32"
      CALL "rm_verify_histogram_total_f32" USING BY REFERENCE RM-AXIS RM-HIST-CASES BY VALUE len1 BY REFERENCE u64 RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_histogram_total" USING BY REFERENCE RM-AXIS RM-HIST-CASES BY VALUE len1 BY REFERENCE u64 RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-u64
  WHEN 35
    MOVE a(1)(1:8) TO u64-value(1:8)
    MOVE u64-value-bits TO qnum
    MOVE a(2)(1:8) TO u64-value(1:8)
    MOVE u64-value-bits TO qden
    MOVE 3 TO first-slot
    PERFORM take-hist1
    IF ty = "f32"
      CALL "rm_verify_error_quantile_f32" USING BY REFERENCE RM-AXIS RM-HIST-CASES BY VALUE len1 qnum qden BY REFERENCE RM-TIER RM-ERROR-DETAIL RETURNING rc
    ELSE
      CALL "rm_verify_error_quantile" USING BY REFERENCE RM-AXIS RM-HIST-CASES BY VALUE len1 qnum qden BY REFERENCE RM-TIER RM-ERROR-DETAIL RETURNING rc
    END-IF
    PERFORM out-tier
