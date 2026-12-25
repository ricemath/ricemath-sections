package body Ricemath_Sections.Uncertain is
   use Errors;
   use Math;

   type Meas_Array is array (Positive range <>) of Measured;
   type Vector is array (Positive range <>) of Real;

   function Image (N : Note) return String is
   begin
      case N.Kind is
         when None        =>
            return "";

         when Near_Limit  =>
            return "near_limit: input" & Natural'Image (N.Input);

         when Unavailable =>
            return "unavailable";
      end case;
   end Image;

   function Value_Of (O : Output) return Real is
   begin
      if O.Note.Kind = Unavailable then
         raise Unavailable_Output with Image (O.Note);
      end if;
      return O.Value;
   end Value_Of;

   function Std_Error (Name : String) return Errors.Error
   is (Invalid_Input,
       To_Text (Name),
       To_Text ("must be finite and not below 0"));

   --  The first std_dev that is negative, infinite or NaN gives an error.
   function Bad_Std (M : Meas_Array) return Natural is
   begin
      for I in M'Range loop
         if not Is_Finite (M (I).Std_Dev) or else M (I).Std_Dev < 0.0 then
            return I;
         end if;
      end loop;
      return 0;
   end Bad_Std;

   --  Standard deviation of one output from its gradient row.
   function Std_Of (G : Vector; M : Meas_Array; Corr : Matrix) return Real is
      Var : Real := 0.0;
      R   : Real;
   begin
      for I in M'Range loop
         for J in M'Range loop
            if Corr'Length (1) = 0 then
               R := (if I = J then 1.0 else 0.0);
            else
               R := Corr (Corr'First (1) + I - 1, Corr'First (2) + J - 1);
            end if;
            Var := Var + G (I) * G (J) * M (I).Std_Dev * M (J).Std_Dev * R;
         end loop;
      end loop;
      return Sqrt (Real'Max (Var, 0.0));
   end Std_Of;

   function Corr_Ok (M : Meas_Array; Corr : Matrix) return Boolean
   is (Corr'Length (1) = 0
       or else (Corr'Length (1) = M'Length
                and then Corr'Length (2) = M'Length));

   function Make
     (V : Real; G : Vector; M : Meas_Array; Corr : Matrix; N : Note)
      return Output
   is
      O : Output;
   begin
      O.Value := V;
      O.Std_Dev := Std_Of (G, M, Corr);
      O.Note := N;
      O.Count := M'Length;
      for I in G'Range loop
         O.Grad (I) := G (I);
      end loop;
      return O;
   end Make;

   --  True when the nominal value, moved by 2 standard deviations, leaves
   --  its range [Low, High].
   function Near (X : Measured; Low, High : Real) return Boolean
   is (X.Value - 2.0 * X.Std_Dev <= Low
       or else X.Value + 2.0 * X.Std_Dev >= High);

   function Flag (B : Boolean) return Real
   is (if B then 1.0 else 0.0);

   --  The first flagged input gives the near_limit note.
   function Near_Note (Flags : Vector) return Note is
   begin
      for I in Flags'Range loop
         if Flags (I) /= 0.0 then
            return (Near_Limit, I);
         end if;
      end loop;
      return (None, 0);
   end Near_Note;

   function Fail (E : Errors.Error) return Result
   is (False, E);
   function Fail (E : Errors.Error) return Moments_Result
   is (False, E);

   --  0 when the inputs are valid, else the position of the bad std_dev
   --  (or M'Last + 1 for a correlation matrix of the wrong size).
   function Pre_Check (M : Meas_Array; Corr : Matrix) return Natural is
      B : constant Natural := Bad_Std (M);
   begin
      if B /= 0 then
         return B;
      elsif not Corr_Ok (M, Corr) then
         return M'Last + 1;
      end if;
      return 0;
   end Pre_Check;

   function Fault_Of (M : Meas_Array; K : Natural) return Errors.Error
   is (if K > M'Last
       then
         Errors.Error'
           (Invalid_Input, To_Text ("correlation"), To_Text ("must be n x n"))
       else Std_Error ("std_dev"));

   function Finish
     (P    : Plain_Torsion.Torsion_Result;
      G    : Vector;
      M    : Meas_Array;
      Corr : Matrix;
      N    : Note) return Result is
   begin
      if not P.Ok then
         return Fail (P.Fault);
      end if;
      return (True, (Kind => Zero_Area), Make (P.Value, G, M, Corr, N));
   end Finish;

   function Torsion_Circle
     (Diameter : Measured; Corr : Matrix := No_Correlation) return Result
   is
      M : constant Meas_Array := [Diameter];
      K : constant Natural := Pre_Check (M, Corr);
      D : constant Real := Diameter.Value;
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      return
        Finish
          (Plain_Torsion.Torsion_Circle (D),
           [Pi * D * D * D / 8.0],
           M,
           Corr,
           Near_Note ([Flag (Near (Diameter, 0.0, Real'Last))]));
   end Torsion_Circle;

   function Torsion_Hollow_Circle
     (Diameter, Thickness : Measured; Corr : Matrix := No_Correlation)
      return Result
   is
      M  : constant Meas_Array := [Diameter, Thickness];
      K  : constant Natural := Pre_Check (M, Corr);
      D  : constant Real := Diameter.Value;
      T  : constant Real := Thickness.Value;
      Di : constant Real := D - 2.0 * T;
      Gq : constant Real := D * D + Di * Di;
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      return
        Finish
          (Plain_Torsion.Torsion_Hollow_Circle (D, T),
           [Pi / 8.0 * (T * Gq + T * (D - T) * (2.0 * D + 2.0 * Di)),
            Pi / 8.0 * (Di * Gq - 4.0 * T * (D - T) * Di)],
           M,
           Corr,
           Near_Note
             ([Flag (Near (Diameter, 2.0 * T, Real'Last)),
               Flag (Near (Thickness, 0.0, D / 2.0))]));
   end Torsion_Hollow_Circle;

   function Torsion_Ellipse
     (Width, Height : Measured; Corr : Matrix := No_Correlation) return Result
   is
      M : constant Meas_Array := [Width, Height];
      K : constant Natural := Pre_Check (M, Corr);
      W : constant Real := Width.Value;
      H : constant Real := Height.Value;
      Q : constant Real := W * W + H * H;
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      return
        Finish
          (Plain_Torsion.Torsion_Ellipse (W, H),
           [Pi * W * W * H * H * H * (W * W + 3.0 * H * H) / (16.0 * Q * Q),
            Pi * H * H * W * W * W * (H * H + 3.0 * W * W) / (16.0 * Q * Q)],
           M,
           Corr,
           Near_Note
             ([Flag (Near (Width, 0.0, Real'Last)),
               Flag (Near (Height, 0.0, Real'Last))]));
   end Torsion_Ellipse;

   function Torsion_Equilateral_Triangle
     (Side : Measured; Corr : Matrix := No_Correlation) return Result
   is
      M : constant Meas_Array := [Side];
      K : constant Natural := Pre_Check (M, Corr);
      S : constant Real := Side.Value;
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      return
        Finish
          (Plain_Torsion.Torsion_Equilateral_Triangle (S),
           [Sqrt (3.0) * S * S * S / 20.0],
           M,
           Corr,
           Near_Note ([Flag (Near (Side, 0.0, Real'Last))]));
   end Torsion_Equilateral_Triangle;

   --  Partial derivatives of J with respect to the long side and the
   --  short side: the derivative of the odd n series of the plain function.
   procedure Rectangle_Slopes (Big, Small : Real; D_Big, D_Small : out Real) is
      Pi4                            : constant Real := Pi * Pi * Pi * Pi;
      Lambda5                        : constant Real := 1.0045237627951396;
      Sum4, Sum5, X, T, Sech2, N, N4 : Real;
      Em, Tail                       : Real;
   begin
      Sum4 := 0.0;
      Tail := 0.0;
      for K in 0 .. 2000 loop
         N := Real (2 * K + 1);
         N4 := N * N * N * N;
         X := N * Pi * Big / (2.0 * Small);
         T := Tanh (X);
         Sech2 := (1.0 - T) * (1.0 + T);
         Sum4 := Sum4 + Sech2 / N4;
         Em := Exp (-2.0 * X);
         Tail := Tail + 2.0 * Em / (1.0 + Em) / (N4 * N);
         exit when K > 5 and then Sech2 / N4 < 1.0E-30;
      end loop;
      Sum5 := Lambda5 - Tail;
      D_Big := Small * Small * Small * (1.0 / 3.0 - 32.0 / Pi4 * Sum4);
      D_Small :=
        Big
        * Small
        * Small
        - 256.0 / (Pi4 * Pi) * Small * Small * Small * Sum5
        + 32.0 / Pi4 * Big * Small * Small * Sum4;
   end Rectangle_Slopes;

   function Torsion_Rectangle
     (Width, Height : Measured; Corr : Matrix := No_Correlation) return Result
   is
      M      : constant Meas_Array := [Width, Height];
      K      : constant Natural := Pre_Check (M, Corr);
      W      : constant Real := Width.Value;
      H      : constant Real := Height.Value;
      Db, Ds : Real := 0.0;
      G      : Vector (1 .. 2) := [0.0, 0.0];
      Flags  : Vector (1 .. 2);
      P      : Plain_Torsion.Torsion_Result;
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      P := Plain_Torsion.Torsion_Rectangle (W, H);
      if not P.Ok then
         return Fail (P.Fault);
      end if;
      Rectangle_Slopes (Real'Max (W, H), Real'Min (W, H), Db, Ds);
      G := (if W >= H then [Db, Ds] else [Ds, Db]);
      Flags :=
        [Flag (Near (Width, 0.0, Real'Last)),
         Flag (Near (Height, 0.0, Real'Last))];
      --  Seam at width = height: both sides give the same value (step 0),
      --  so the corner rule applies: take the side with the larger std_dev.
      if Absolute (W - H) <= 2.0 * Hypot (Width.Std_Dev, Height.Std_Dev) then
         declare
            Other : constant Vector (1 .. 2) := [G (2), G (1)];
         begin
            if Std_Of (Other, M, Corr) > Std_Of (G, M, Corr) then
               G := Other;
            end if;
            if Flags (1) = 0.0 and then Flags (2) = 0.0 then
               Flags (1) := 1.0;
            end if;
         end;
      end if;
      return Finish (P, G, M, Corr, Near_Note (Flags));
   end Torsion_Rectangle;

   function Shift
     (Ixx, Iyy, Ixy, Area, Dx, Dy : Measured; Corr : Matrix := No_Correlation)
      return Moments_Result
   is
      M : constant Meas_Array := [Ixx, Iyy, Ixy, Area, Dx, Dy];
      K : constant Natural := Pre_Check (M, Corr);
      P : Plain_Transform.Values.Moments;
      A : constant Real := Area.Value;
      X : constant Real := Dx.Value;
      Y : constant Real := Dy.Value;
      N : constant Note := (None, 0);
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      P :=
        Plain_Transform.Shift
          (Plain_Transform.Values.Moments'(Ixx.Value, Iyy.Value, Ixy.Value),
           A,
           X,
           Y);
      return
        (True,
         (Kind => Zero_Area),
         (Make (P.Ixx, [1.0, 0.0, 0.0, Y * Y, 0.0, 2.0 * A * Y], M, Corr, N),
          Make (P.Iyy, [0.0, 1.0, 0.0, X * X, 2.0 * A * X, 0.0], M, Corr, N),
          Make (P.Ixy, [0.0, 0.0, 1.0, X * Y, A * Y, A * X], M, Corr, N)));
   end Shift;

   function Rotate
     (Ixx, Iyy, Ixy, Angle : Measured; Corr : Matrix := No_Correlation)
      return Moments_Result
   is
      M  : constant Meas_Array := [Ixx, Iyy, Ixy, Angle];
      K  : constant Natural := Pre_Check (M, Corr);
      P  : Plain_Transform.Values.Moments;
      N  : constant Note := (None, 0);
      A2 : constant Real := 2.0 * Angle.Value;
      S  : Real;
      C  : Real;
      D  : constant Real := Ixx.Value - Iyy.Value;
      E  : constant Real := 2.0 * Ixy.Value;
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      P :=
        Plain_Transform.Rotate
          (Plain_Transform.Values.Moments'(Ixx.Value, Iyy.Value, Ixy.Value),
           Angle.Value);
      if not Is_Finite (A2) then
         return Fail (Std_Error ("angle"));
      end if;
      S := Sin (A2);
      C := Cos (A2);
      return
        (True,
         (Kind => Zero_Area),
         (Make
            (P.Ixx,
             [(1.0 + C) / 2.0, (1.0 - C) / 2.0, -S, -D * S - E * C],
             M,
             Corr,
             N),
          Make
            (P.Iyy,
             [(1.0 - C) / 2.0, (1.0 + C) / 2.0, S, D * S + E * C],
             M,
             Corr,
             N),
          Make (P.Ixy, [S / 2.0, -S / 2.0, C, D * C - E * S], M, Corr, N)));
   end Rotate;

   function Fail (E : Errors.Error) return Principal_Result
   is (False, E);

   function Principal
     (Ixx, Iyy, Ixy : Measured; Corr : Matrix := No_Correlation)
      return Principal_Result
   is
      M     : constant Meas_Array := [Ixx, Iyy, Ixy];
      K     : constant Natural := Pre_Check (M, Corr);
      N0    : constant Note := (None, 0);
      NL    : constant Note := (Near_Limit, 1);
      P     : constant Plain_Transform.Values.Principal :=
        Plain_Transform.Principal
          (Plain_Transform.Values.Moments'(Ixx.Value, Iyy.Value, Ixy.Value));
      D     : constant Real := Ixx.Value - Iyy.Value;
      C     : constant Real := Ixy.Value;
      R     : constant Real := Math.Hypot (D * 0.5, C);
      Gd    : constant Real := (if R > 0.0 then D * 0.25 / R else 0.0);
      Gc    : constant Real := (if R > 0.0 then C / R else 0.0);
      Q     : constant Real := D * D + 4.0 * C * C;
      Sd_A  : constant Real := Std_Of ([0.5, -0.5, 0.0], M, Corr);
      Sd_B  : constant Real := Std_Of ([0.0, 0.0, 1.0], M, Corr);
      Sd_Dc : constant Real := Sqrt (Sd_A * Sd_A + Sd_B * Sd_B);
      Warn  : constant Note := (if R - 2.0 * Sd_Dc <= 0.0 then NL else N0);
      Jump  : constant Boolean :=
        Q = 0.0
        or else (D < 0.0
                 and then Ixy.Std_Dev > 0.0
                 and then (abs C) - 2.0 * Ixy.Std_Dev <= 0.0);
      Theta : Output;
   begin
      if K /= 0 then
         return Fail (Fault_Of (M, K));
      end if;
      if Jump then
         Theta :=
           (Value   => P.Theta,
            Std_Dev => 0.0,
            Note    => (Unavailable, 0),
            Count   => 0,
            Grad    => [others => 0.0]);
      else
         Theta := Make (P.Theta, [C / Q, -C / Q, -D / Q], M, Corr, N0);
      end if;
      return
        (True,
         (Kind => Zero_Area),
         (I1    =>
            Make (P.I1, [0.5 + Gd, 0.5 - Gd, Gc], M, Corr, Warn),
          I2    =>
            Make (P.I2, [0.5 - Gd, 0.5 + Gd, -Gc], M, Corr, Warn),
          Theta => Theta));
   end Principal;
end Ricemath_Sections.Uncertain;
