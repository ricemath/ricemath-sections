"""Patch fortran/src/ricemath_sections.f90 with the generic uncertain forms.

The forms sit over the C _propagate calls. The patch is idempotent.

Usage: python3 tools/gen_uncertain_fortran.py
(standard library only; run from the repository root)
"""
import re
from pathlib import Path

FNS = [
    ("torsion_circle", ["diameter"], 1),
    ("torsion_hollow_circle", ["diameter", "thickness"], 1),
    ("torsion_ellipse", ["width", "height"], 1),
    ("torsion_equilateral_triangle", ["side"], 1),
    ("torsion_rectangle", ["width", "height"], 1),
    ("shift", ["ixx", "iyy", "ixy", "area", "dx", "dy"], 3),
    ("rotate", ["ixx", "iyy", "ixy", "angle"], 3),
    ("principal", ["ixx", "iyy", "ixy"], 3),
]
# Output field names of the procedures whose outputs are not moments.
OUT_FIELDS = {"principal": ["i1", "i2", "theta"]}
OUT_TYPES = {"principal": "principal_u"}
o = []
w = o.append
w("""\
  ! BEGIN GENERATED UNCERTAIN DECLARATIONS (tools/gen_uncertain_fortran.py; do not edit by hand)
  ! Optional uncertain numbers. A caller who does not want \
uncertainty never uses these names: each generic
  ! name below is the name of the plain procedure, \
and the plain procedure stays a specific procedure of it.
  ! The _u procedures call the C functions with the ending _propagate.
  ! ALWAYS READ the note component of each output: \
status 0 does not mean note 0.
""")
w("""
  integer(c_int32_t), parameter :: RM_NOTE_NEAR_LIMIT = 1
  integer(c_int32_t), parameter :: RM_NOTE_UNAVAILABLE = 2

  ! One measured number: value and standard deviation (in the unit of the value).
  type :: measured
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type measured

  ! One uncertain output: value, std_dev, note (0, or kind + 256 * (input position + 1)) and the
  ! gradient (the partial derivative of each input, in the order of the plain procedure).
  type :: measured_out
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    integer(c_int32_t) :: note = 0
    integer :: n_grad = 0
    real(c_double) :: grad(6) = 0.0_c_double
  end type measured_out

  type :: moments_u
    type(measured_out) :: ixx, iyy, ixy
  end type moments_u

  type :: principal_u
    type(measured_out) :: i1, i2, theta
  end type principal_u
""")
w("""
  interface
    function rm_cnote_text(note) bind(c, name='rm_sections_note_text')
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: rm_cnote_text
    end function rm_cnote_text
""")
for n, _a, _k in FNS:
    w(f"""    integer(c_int32_t) function rm_cprop_{n}(value, std_dev, corr, ov, os, on, \
og, detail) &
        bind(c, name='rm_sections_{n}_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_{n}
""")
w("""  end interface
  ! END GENERATED UNCERTAIN DECLARATIONS
""")
w("""  ! BEGIN GENERATED UNCERTAIN PROCEDURES (do not edit by hand)

  ! The text of a note (empty for note 0).
  function rm_note_text(note) result(s)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: s
    s = rm_c_string(rm_cnote_text(note))
  end function rm_note_text

  ! The kind of a note: 0 none, 1 near_limit, 2 unavailable.
  integer function rm_note_kind(note)
    integer(c_int32_t), intent(in) :: note
    rm_note_kind = int(iand(note, 255_c_int32_t))
  end function rm_note_kind

  ! The zero-based position of the input that a note names, or -1.
  integer function rm_note_input(note)
    integer(c_int32_t), intent(in) :: note
    rm_note_input = int(note / 256) - 1
    if (note <= 0) rm_note_input = -1
  end function rm_note_input

  ! Fill one measured_out from the arrays of a _propagate call.
  subroutine rm_u_fill(o, v, s, nt, g, n)
    type(measured_out), intent(out) :: o
    real(c_double), intent(in) :: v, s, g(:)
    integer(c_int32_t), intent(in) :: nt
    integer, intent(in) :: n
    o%value = v
    o%std_dev = s
    o%note = nt
    o%n_grad = n
    o%grad(1:n) = g(1:n)
  end subroutine rm_u_fill
""")
for n, a, k in FNS:
    ni = len(a)
    args = ", ".join(a)
    w(f"""
  integer(c_int32_t) function rm_sections_{n}_u({args}, out, detail, corr) result(status)
""")
    for x in a:
        w(f"    type(measured), intent(in) :: {x}\n")
    outt = "measured_out" if k == 1 else OUT_TYPES.get(n, "moments_u")
    fields = OUT_FIELDS.get(n, ["ixx", "iyy", "ixy"])
    w(f"""    type({outt}), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr({ni},{ni})
    real(c_double) :: v({ni}), s({ni}), c({ni*ni}), ov({k}), os({k}), g({k*ni})
    integer(c_int32_t) :: on({k})
""")
    w("    v = [" + ", ".join(f"{x}%value" for x in a) + "]\n")
    w("    s = [" + ", ".join(f"{x}%std_dev" for x in a) + "]\n")
    w(f"""    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [{ni*ni}])
      status = rm_cprop_{n}(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_{n}(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
""")
    if k == 1:
        w(f"    call rm_u_fill(out, ov(1), os(1), on(1), g, {ni})\n")
    else:
        for i, f in enumerate(fields):
            w(f"    call rm_u_fill(out%{f}, ov({i+1}), os({i+1}), on({i+1}), \
g({i*ni+1}:{(i+1)*ni}), {ni})\n")
    w(f"  end function rm_sections_{n}_u\n")
w("  ! END GENERATED UNCERTAIN PROCEDURES\n")
path = "fortran/src/ricemath_sections.f90"
text = Path(path).read_text()
pattern = r"  ! BEGIN GENERATED UNCERTAIN.*?  ! END GENERATED UNCERTAIN [A-Z]+\n"
text = re.sub(pattern, "", text, flags=re.DOTALL)
joined = "".join(o)
decl, procs = joined.split("  ! BEGIN GENERATED UNCERTAIN PROCEDURES (do not edit by hand)\n")
procs = "  ! BEGIN GENERATED UNCERTAIN PROCEDURES (do not edit by hand)\n" + procs
i = text.index("\ncontains\n")
text = text[:i] + "\n" + decl + text[i:]
j = text.index("\nend module ricemath_sections")
text = text[:j] + "\n" + procs + text[j:]
Path(path).write_text(text)
