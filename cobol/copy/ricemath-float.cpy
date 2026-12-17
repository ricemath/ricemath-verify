*> How to pass a float (f32) BY VALUE. GnuCOBOL sends a COMP-1 passed
*> BY VALUE as a double, so the C function reads a wrong number.
*> MOVE your number to RM-F32-A (or RM-F32-B) and pass RM-F32-PASS-A
*> (or RM-F32-PASS-B) BY VALUE. For x86-64 and ARM64.
01 RM-F32-SLOT-A.
   05 RM-F32-A                  COMP-1.
   05 FILLER                    PIC X(4) VALUE LOW-VALUES.
01 RM-F32-PASS-A REDEFINES RM-F32-SLOT-A COMP-2.
01 RM-F32-SLOT-B.
   05 RM-F32-B                  COMP-1.
   05 FILLER                    PIC X(4) VALUE LOW-VALUES.
01 RM-F32-PASS-B REDEFINES RM-F32-SLOT-B COMP-2.
