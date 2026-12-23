       identification division.
       program-id. formed.
       environment division.
       input-output section.
       file-control.
           select input-file assign to input-path
               organization line sequential.
       data division.
       file section.
       fd input-file.
       01 input-line pic x(2048).
       working-storage section.
       01 input-path pic x(80).
       01 precision-name pic x(8).
       01 shape-name pic x(16).
       01 case-name pic x(16).
       01 text-values.
          02 txt pic x(160) occurs 11 times.
       01 params.
          02 p usage comp-2 occurs 5 times.
       01 floats.
          02 f usage comp-1 occurs 5 times.
       01 float-bits redefines floats.
          02 fu binary-long unsigned occurs 5 times.
       01 call-floats.
          02 v usage comp-2 occurs 5 times.
       01 call-bits redefines call-floats.
          02 vu binary-double unsigned occurs 5 times.
       01 result-space.
          02 result-value usage comp-2 occurs 24 times.
       01 small-results redefines result-space.
          02 small-value usage comp-1 occurs 48 times.
       01 expected-values.
          02 expected usage comp-2 occurs 6 times.
       01 number-text pic x(170).
       01 number-format pic x(4) value z"%lf".
       01 actual usage comp-2.
       01 scale-value usage comp-2.
       01 epsilon-value usage comp-2.
       01 st binary-long signed.
       01 file-no binary-long.
       01 i binary-long.
       01 row-count binary-long value 0.
       01 eof-flag binary-long.
       01 failures binary-long value 0.
       procedure division.
           perform varying file-no from 1 by 1 until file-no > 2
               if file-no = 1
                   move 'tests/data/fillets.tsv' to input-path
               else
                   move 'tests/data/tapered.tsv' to input-path
               end-if
               open input input-file
               move 0 to eof-flag
               perform until eof-flag = 1
                   read input-file at end move 1 to eof-flag
                   end-read
                   if eof-flag = 0 and input-line(1:1) not = '#'
                       perform check-row
                   end-if
               end-perform
               close input-file
           end-perform
           if row-count not = 70 add 1 to failures end-if
           display 'formed: rows=' row-count ' failures=' failures
           if failures not = 0 move 1 to return-code end-if
           goback.
       check-row.
           unstring input-line delimited by x'09'
               into precision-name shape-name case-name
               txt(1) txt(2) txt(3) txt(4) txt(5)
               txt(6) txt(7) txt(8) txt(9) txt(10) txt(11)
           end-unstring
           perform varying i from 1 by 1 until i > 5
               move spaces to number-text
               string function trim(txt(i)) x'00'
                   into number-text end-string
               call static "sscanf" using by reference number-text
                   by reference number-format p(i) returning st
               end-call
               if st not = 1 add 1 to failures end-if
           end-perform
           perform varying i from 1 by 1 until i > 6
               move spaces to number-text
               string function trim(txt(i + 5)) x'00'
                   into number-text end-string
               call static "sscanf" using by reference number-text
                   by reference number-format expected(i) returning st
               end-call
               if st not = 1 add 1 to failures end-if
           end-perform
           perform call-shape
           if st not = 0 add 1 to failures end-if
           move 2.2204460492503131E-16 to epsilon-value
           if precision-name = 'f32'
               move 1.1920928955078125E-7 to epsilon-value
           end-if
           perform varying i from 1 by 1 until i > 6
               move result-value(i) to actual
               if precision-name = 'f32'
                   move small-value(i) to actual
               end-if
               compute scale-value = function abs(expected(i))
               if i = 6
                   compute scale-value = expected(4) + expected(5)
               end-if
               if function abs(actual - expected(i)) >
                   128 * epsilon-value * scale-value
                   add 1 to failures
               end-if
           end-perform
           move -1 to p(5)
           perform call-shape
           if function mod(st, 256) not = 1
               add 1 to failures
           end-if
           add 1 to row-count.
       call-shape.
           perform varying i from 1 by 1 until i > 5
               move p(i) to f(i)
               move fu(i) to vu(i)
           end-perform
           evaluate true
             when file-no = 1 and shape-name = 'channel'
               if precision-name = 'f32'
                 call "rm_sections_channel_filleted_f32" using
                   by value v(1) v(2) v(3) v(4) v(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               else
                 call "rm_sections_channel_filleted" using
                   by value p(1) p(2) p(3) p(4) p(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               end-if
             when file-no = 1 and shape-name = 'tee'
               if precision-name = 'f32'
                 call "rm_sections_tee_filleted_f32" using
                   by value v(1) v(2) v(3) v(4) v(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               else
                 call "rm_sections_tee_filleted" using
                   by value p(1) p(2) p(3) p(4) p(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               end-if
             when file-no = 1 and shape-name = 'angle'
               if precision-name = 'f32'
                 call "rm_sections_angle_filleted_f32" using
                   by value v(2) v(1) v(3) v(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               else
                 call "rm_sections_angle_filleted" using
                   by value p(2) p(1) p(3) p(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               end-if
             when file-no = 2 and shape-name = 'i'
               if precision-name = 'f32'
                 call "rm_sections_i_shape_symmetric_tapered_f32" using
                   by value v(1) v(2) v(3) v(4) v(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               else
                 call "rm_sections_i_shape_symmetric_tapered" using
                   by value p(1) p(2) p(3) p(4) p(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               end-if
             when file-no = 2 and shape-name = 'channel'
               if precision-name = 'f32'
                 call "rm_sections_channel_tapered_f32" using
                   by value v(1) v(2) v(3) v(4) v(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               else
                 call "rm_sections_channel_tapered" using
                   by value p(1) p(2) p(3) p(4) p(5)
                   by reference result-space
                   by value 0
                   returning st
                 end-call
               end-if
             when other move 7 to st
           end-evaluate.
