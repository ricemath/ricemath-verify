*> The structs of capi/include/ricemath_verify.h, for 64-bit systems.
*> FILLER items are the padding of the C struct. Do not remove them.
01 RM-ERROR-DETAIL.
   05 RM-DETAIL-CODE            BINARY-LONG.
   05 RM-DETAIL-SET             BINARY-LONG UNSIGNED.
   05 RM-DETAIL-EXPECTED        BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-FOUND           BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-INDEX           BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-EXPECTED-VALUE  COMP-2.
   05 RM-DETAIL-FOUND-VALUE     COMP-2.
   05 RM-DETAIL-FIELD           PIC X(32).
   05 RM-DETAIL-REASON          PIC X(128).
01 RM-ULP-MAXIMUM.
   05 RM-ULPMAX-VALUE           COMP-2.
   05 RM-ULPMAX-INDEX           BINARY-C-LONG UNSIGNED.
*> Kind 0 = absolute and relative bounds, kind 1 = ULPs.
01 RM-TOLERANCE.
   05 RM-TOL OCCURS 3.
      10 RM-TOL-KIND            BINARY-LONG.
      10 FILLER                 PIC X(4).
      10 RM-TOL-ABS             COMP-2.
      10 RM-TOL-REL             COMP-2.
      10 RM-TOL-ULPS            BINARY-DOUBLE UNSIGNED.
01 RM-TOLERANCE-F32.
   05 RM-TOLF OCCURS 3.
      10 RM-TOLF-KIND           BINARY-LONG.
      10 RM-TOLF-ABS            COMP-1.
      10 RM-TOLF-REL            COMP-1.
      10 FILLER                 PIC X(4).
      10 RM-TOLF-ULPS           BINARY-DOUBLE UNSIGNED.
01 RM-TIER.
   05 RM-TIER-VALUE             BINARY-C-LONG UNSIGNED.
   05 RM-TIER-PRESENT           BINARY-LONG.
   05 FILLER                    PIC X(4).
01 RM-GROWTH.
   05 RM-GROWTH-EXPONENT        COMP-2.
   05 RM-GROWTH-INTERCEPT       COMP-2.
01 RM-GROWTH-F32.
   05 RM-GROWTHF-EXPONENT       COMP-1.
   05 RM-GROWTHF-INTERCEPT      COMP-1.
01 RM-ABS-MAXIMUM.
   05 RM-ABSMAX-VALUE           COMP-2.
   05 RM-ABSMAX-INDEX           BINARY-C-LONG UNSIGNED.
01 RM-ABS-MAXIMUM-F32.
   05 RM-ABSMAXF-VALUE          COMP-1.
   05 FILLER                    PIC X(4).
   05 RM-ABSMAXF-INDEX          BINARY-C-LONG UNSIGNED.
01 RM-DISTANCE-MAXIMUM.
   05 RM-DISTMAX-VALUE          BINARY-DOUBLE UNSIGNED.
   05 RM-DISTMAX-INDEX          BINARY-C-LONG UNSIGNED.
01 RM-TABLE.
   05 RM-TABLE-COLUMNS          BINARY-C-LONG UNSIGNED.
   05 RM-TABLE-HEADER           BINARY-C-LONG UNSIGNED.
   05 RM-TABLE-RECORDS          BINARY-C-LONG UNSIGNED.
*> Set RM-SCORE-CASES with: SET RM-SCORE-CASES TO ADDRESS OF your-cases.
*> Each case is: index BINARY-C-LONG UNSIGNED, input COMP-2,
*> expected COMP-2, got COMP-2 (f32: expected COMP-1, got COMP-1).
*> Axis 0 = linear, 1 = log10.
01 RM-SCORE.
   05 RM-SCORE-TIER OCCURS 3.
      10 RM-SCORE-TIER-KIND     BINARY-LONG.
      10 FILLER                 PIC X(4).
      10 RM-SCORE-TIER-ABS      COMP-2.
      10 RM-SCORE-TIER-REL      COMP-2.
      10 RM-SCORE-TIER-ULPS     BINARY-DOUBLE UNSIGNED.
   05 RM-SCORE-AXIS             BINARY-LONG.
   05 FILLER                    PIC X(4).
   05 RM-SCORE-LO               COMP-2.
   05 RM-SCORE-HI               COMP-2.
   05 RM-SCORE-CASES            USAGE POINTER.
   05 RM-SCORE-LEN              BINARY-C-LONG UNSIGNED.
01 RM-SCORE-F32.
   05 RM-SCOREF-TIER OCCURS 3.
      10 RM-SCOREF-TIER-KIND    BINARY-LONG.
      10 RM-SCOREF-TIER-ABS     COMP-1.
      10 RM-SCOREF-TIER-REL     COMP-1.
      10 FILLER                 PIC X(4).
      10 RM-SCOREF-TIER-ULPS    BINARY-DOUBLE UNSIGNED.
   05 RM-SCOREF-AXIS            BINARY-LONG.
   05 FILLER                    PIC X(4).
   05 RM-SCOREF-LO              COMP-2.
   05 RM-SCOREF-HI              COMP-2.
   05 RM-SCOREF-CASES           USAGE POINTER.
   05 RM-SCOREF-LEN             BINARY-C-LONG UNSIGNED.
01 RM-AXIS.
   05 RM-AXIS-KIND              BINARY-LONG.
   05 FILLER                    PIC X(4).
   05 RM-AXIS-LO                COMP-2.
   05 RM-AXIS-HI                COMP-2.
*> Kind 0 = bin, 1 = under, 2 = over, 3 = NaN.
01 RM-X-BIN.
   05 RM-XBIN-KIND              BINARY-LONG.
   05 FILLER                    PIC X(4).
   05 RM-XBIN-INDEX             BINARY-C-LONG UNSIGNED.
*> A borrowed piece of text: its address and its length in bytes.
01 RM-TEXT-LIST.
   05 RM-TEXT OCCURS 1024.
      10 RM-TEXT-DATA           USAGE POINTER.
      10 RM-TEXT-LEN            BINARY-C-LONG UNSIGNED.
*> Kind 0 = value, 1 = NoValue, 2 = InvalidInput, 3 = Format, 4 = Io.
01 RM-EXPECT.
   05 RM-EXPECT-KIND            BINARY-LONG.
   05 FILLER                    PIC X(4).
   05 RM-EXPECT-NAME-DATA       USAGE POINTER.
   05 RM-EXPECT-NAME-LEN        BINARY-C-LONG UNSIGNED.
   05 RM-EXPECT-LINE            BINARY-C-LONG UNSIGNED.
*> Cases of the histogram calls: input x, ULP distance, present flag (0 = no distance).
*> The histogram has 4 input bins and 8 error bins; RM-HIST-OUT has 35 counts (32 cells, under, over, nan).
01 RM-HIST-CASES.
   05 RM-HCASE OCCURS 64.
      10 RM-HCASE-X             COMP-2.
      10 RM-HCASE-ULPS          BINARY-DOUBLE UNSIGNED.
      10 RM-HCASE-PRESENT       BINARY-LONG.
      10 FILLER                 PIC X(4).
01 RM-HIST-OUT.
   05 RM-HIST-CELL              BINARY-DOUBLE UNSIGNED OCCURS 35.
