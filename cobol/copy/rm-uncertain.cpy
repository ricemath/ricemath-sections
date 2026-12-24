      *> Optional: numbers with an uncertainty. Copy this book only when you want an uncertainty.
      *> A program that does not copy it does not change. The entries end in -U.
      *> Call the C functions with the ending _propagate, because COBOL passes arrays by reference.
      *> Fill RM-U-VALUE(i) and RM-U-STD-DEV(i) with one element for each input, in the order of the
      *> plain function (std_dev 0 is an exact input), then CALL "rm_sections_<name>_propagate"
      *> USING BY REFERENCE RM-U-VALUE-U RM-U-STD-DEV-U RM-U-CORR-U RM-U-OUT-VALUE-U
      *> RM-U-OUT-STD-DEV-U RM-U-NOTE-U RM-U-GRAD-U RM-DETAIL. Pass OMITTED for RM-U-CORR-U when the inputs are independent.
      *> The outputs are in the order of the plain result: one for torsion, ixx iyy ixy for shift
      *> and rotate. RM-U-GRAD(i) is outputs x inputs, row by row.
      *> ALWAYS READ RM-U-NOTE(i) of each output: status 0 does not mean note 0.
      *> note = kind + 256 * (input position + 1); kind 1 is near_limit (the result is valid),
      *> kind 2 is unavailable (value and std_dev are NaN). CALL "rm_sections_note_text" gives the text.
       78 RM-NOTE-NEAR-LIMIT-U      VALUE 1.
       78 RM-NOTE-UNAVAILABLE-U     VALUE 2.
       78 RM-BAD-STD-DEV-U          VALUE 8.
       78 RM-BAD-CORRELATION-U      VALUE 9.
       01 RM-U-VALUE-U.
          05 RM-U-VALUE COMP-2 OCCURS 6.
       01 RM-U-STD-DEV-U.
          05 RM-U-STD-DEV COMP-2 OCCURS 6.
       01 RM-U-CORR-U.
          05 RM-U-CORR COMP-2 OCCURS 36.
       01 RM-U-OUT-VALUE-U.
          05 RM-U-OUT-VALUE COMP-2 OCCURS 3.
       01 RM-U-OUT-STD-DEV-U.
          05 RM-U-OUT-STD-DEV COMP-2 OCCURS 3.
       01 RM-U-NOTE-U.
          05 RM-U-NOTE BINARY-LONG SIGNED OCCURS 3.
       01 RM-U-GRAD-U.
          05 RM-U-GRAD COMP-2 OCCURS 18.
       01 RM-U-NOTE-KIND-U  BINARY-LONG SIGNED.
       01 RM-U-NOTE-INPUT-U BINARY-LONG SIGNED.
       01 RM-U-NOTE-PTR-U   USAGE POINTER.
