with Ada.Strings.Fixed;
with AUnit.Assertions;
with Ricemath_Fixture;
with Ricemath_Sections.Errors;
with Ricemath_Sections.Torsion;
with Ricemath_Sections.Transform;
package body Ricemath_Torsion_Tests is
   use AUnit.Assertions;
   use Ricemath_Fixture;
   use Ricemath_Sections.Errors;
   generic
      type Real is digits <>;
   procedure Check_Torsion (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given every torsion fixture row, when it is replayed, then values
   --  meet the row tolerance and error rows give the kind and input name.
   procedure Check_Torsion (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tor is new Ricemath_Sections.Torsion (Real);
      use Tor;
      type Real_Array is array (Positive range <>) of Real;
      Suffix : constant String := (if Real'Digits = Float'Digits then "_f32" else "");
      Tab : constant Table := Read ("tests/fixtures/torsion" & Suffix & ".tsv");
      function Params (S : String) return Real_Array is
         N     : constant Natural := 1 + Ada.Strings.Fixed.Count (S, ",");
         R     : Real_Array (1 .. N);
         First : Positive := S'First;
         Stop  : Natural;
         V     : Long_Float;
         P     : Boolean;
      begin
         for I in R'Range loop
            Stop := Ada.Strings.Fixed.Index (S, ",", First);
            if Stop = 0 then Stop := S'Last + 1; end if;
            Parse (S (First .. Stop - 1), V, P);
            R (I) := Real (V); First := Stop + 1;
         end loop;
         return R;
      end Params;
      function Pairs (P : Real_Array) return Segments is
        [for I in 0 .. P'Length / 2 - 1 =>
           (P (P'First + 2 * I), P (P'First + 2 * I + 1))];
      function Call (Item : String; P : Real_Array) return Torsion_Result is
        (if Item = "torsion_circle" then Torsion_Circle (P (1))
         elsif Item = "torsion_hollow_circle" then Torsion_Hollow_Circle (P (1), P (2))
         elsif Item = "torsion_ellipse" then Torsion_Ellipse (P (1), P (2))
         elsif Item = "torsion_equilateral_triangle" then Torsion_Equilateral_Triangle (P (1))
         elsif Item = "torsion_rectangle" then Torsion_Rectangle (P (1), P (2))
         elsif Item = "torsion_thin_wall_closed"
         then Torsion_Thin_Wall_Closed (P (1), Pairs (P (2 .. P'Last)))
         else Torsion_Thin_Wall_Open_Approx (Pairs (P)));
   begin
      for R in 1 .. Row_Count (Tab) loop
         declare
            Item : constant String := Field (Tab, R, 1);
            Want : constant String := Field (Tab, R, 5);
            P    : constant Real_Array := Params (Field (Tab, R, 3));
            Z    : constant Torsion_Result := Call (Item, P);
            Z2   : Torsion_Result;
            Id   : constant String := Field (Tab, R, 2) & Suffix;
         begin
            if Want = "-" then
               Assert (Z.Ok, "value row " & Id);
               Assert
                 (Matches (Tab, R, "j", Long_Float (Z.Value),
                    Long_Float (Real'Model_Epsilon)),
                  "tolerance " & Id);
               Z2 := Call (Item, [for I in P'Range => P (I) *
                 (if Item = "torsion_thin_wall_closed" and I = 1 then 4.0 else 2.0)]);
               Assert (Z2.Ok, "scaled row " & Id);
               Assert (Within (Long_Float (Z2.Value), 16.0 * Long_Float (Z.Value),
                 4.0, Long_Float (Real'Model_Epsilon),
                 16.0 * abs Long_Float (Z.Value)), "scale relation " & Id);
            else
               Assert (not Z.Ok, "error row " & Id);
               if Want = "OutOfRange" then
                  Assert (Z.Fault.Kind = Out_Of_Range and then Image (Z.Fault.Field) = "j", Id);
               else
                  Assert
                    (Z.Fault.Kind = Invalid_Input
                     and then "InvalidInput:" & Image (Z.Fault.Name) = Want,
                     "kind and name " & Id);
               end if;
            end if;
         end;
      end loop;
      Assert (Row_Count (Tab) = 110, "row count");
      --  Given an empty list, when it is checked, then the reason says so.
      Assert (Image (Torsion_Thin_Wall_Open_Approx ([1 .. 0 => (1.0, 1.0)]).Fault.Reason)
              = "must not be empty", "empty segments");
   end Check_Torsion;
   procedure Test_Torsion_Float is new Check_Torsion (Float);
   procedure Test_Torsion_Long is new Check_Torsion (Long_Float);
   generic
      type Real is digits <>;
   procedure Check_Transform (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Port of the Rust tests of src/transform.rs.
   procedure Check_Transform (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tr is new Ricemath_Sections.Transform (Real);
      use Tr;
      use type Tr.Values.Moments;
      subtype Moments is Tr.Values.Moments;
      subtype Principal_Value is Tr.Values.Principal;
      --  Rust uses 1e-14 for f64; f32 uses the Go port bound.
      Tol : constant Real :=
        (if Real'Digits = Float'Digits then 5.0E-6 else 1.0E-14);
      function Near (A, B : Real) return Boolean is (abs (A - B) <= Tol);
      M   : constant Moments := (5.0, 2.0, 1.5);
   begin
      --  Given moments, when shifted, rotated or reduced, then the rules hold.
      Assert (Shift ((1.0, 2.0, 0.5), 4.0, 2.0, -1.0) = (5.0, 18.0, -7.5), "shift");
      for K in 0 .. 11 loop
         declare
            R : constant Moments := Rotate (M, 0.3 * Real (K));
            Q : constant Principal_Value := Principal (R);
         begin
            Assert (Near (R.Ixx + R.Iyy, 7.0), "trace");
            Assert (Near (Principal (M).I1, Q.I1) and Near (Principal (M).I2, Q.I2), "principal");
         end;
      end loop;
      declare
         P : Principal_Value := Principal (M);
         R : constant Moments := Rotate (M, P.Theta);
      begin
         Assert (Near (R.Ixx, P.I1) and abs R.Ixy <= Tol, "principal axis");
         P := Principal ((1.0, 4.0, 0.0));
         Assert (P.I1 = 4.0 and P.I2 = 1.0 and P.Theta = Tr.Math.Pi * 0.5, "diagonal");
      end;
      Assert (Rotate (M, 0.0) = M, "zero");
   end Check_Transform;
   procedure Test_Transform_Float is new Check_Transform (Float);
   procedure Test_Transform_Long is new Check_Transform (Long_Float);
   generic
      type Real is digits <>;
   procedure Transform_Edges (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given diagonal and extreme tensors, when transformed, then Rust's
   --  endpoint rule and bit identity hold, including signed zero.
   procedure Transform_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tr is new Ricemath_Sections.Transform (Real);
      use Tr;
      use Values;
      Z : constant Real := Real'Copy_Sign (0.0, -1.0);
      Small : constant Real :=
        Real'Value (if Real'Digits = Float'Digits then "1.0E-30"
                    else "1.0E-300");
      Large : constant Real := 1.0 / Small;
      type Samples is array (Positive range <>) of Values.Moments;
      Cases : constant Samples :=
        [(5.0, 2.0, 1.5), (1.0 / 3.0, 2.0 / 7.0, -0.1),
         (Small, Large, Z)];
      P : Values.Principal;
      R : Values.Moments;
      Inf64, Nan64 : Long_Float;
      Present : Boolean;
   begin
      for M of Cases loop
         R := Rotate (M, 0.0);
         Assert (R = M and then
                 Real'Copy_Sign (1.0, R.Ixy) = Real'Copy_Sign (1.0, M.Ixy),
                 "zero rotation preserves bits");
         R := Rotate (M, Z);
         Assert (R = M and then
                 Real'Copy_Sign (1.0, R.Ixy) = Real'Copy_Sign (1.0, M.Ixy),
                 "negative zero rotation preserves bits");
      end loop;
      P := Tr.Principal ((1.0, 1.0, Z));
      Assert (P.I1 = 1.0 and P.I2 = 1.0 and P.Theta = 0.0,
              "isotropic diagonal");
      P := Tr.Principal ((1.0, 4.0, Real (Long_Float'(1.0E-30))));
      Assert (P.Theta = Math.Pi * 0.5, "excluded angle endpoint");
      Parse ("inf", Inf64, Present);
      Parse ("nan", Nan64, Present);
      R := Rotate ((5.0, 2.0, 1.5), Real (Inf64));
      Assert (Math.Is_Nan (R.Ixx) and Math.Is_Nan (R.Ixy),
              "infinite angle propagates NaN");
      P := Tr.Principal ((5.0, 2.0, Real (Nan64)));
      Assert (Math.Is_Nan (P.I1) and Math.Is_Nan (P.Theta),
              "NaN tensor propagates NaN");
      P := Tr.Principal ((5.0, 2.0, Real (Inf64)));
      Assert (P.Theta = -Math.Pi * 0.25, "infinite product angle");
      P := Tr.Principal ((Real (Inf64), 2.0, 1.0));
      Assert (P.Theta = 0.0 and Real'Copy_Sign (1.0, P.Theta) = -1.0,
              "infinite axial moment angle");
      P := Tr.Principal ((-Real (Inf64), 2.0, 1.0));
      Assert (P.Theta = Math.Pi * 0.5, "infinite negative axial moment");
      P := Tr.Principal ((Real (Inf64), 2.0, Real (Inf64)));
      Assert (P.Theta = -Math.Pi * 0.125, "two infinite angle arguments");
   end Transform_Edges;
   procedure Edges_Float is new Transform_Edges (Float);
   procedure Edges_Long is new Transform_Edges (Long_Float);
   generic
      type Real is digits <>;
   procedure Solid_Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given solid sections, when torsion is computed, then circular polar
   --  identities, axis symmetry, and the rectangular thin limit hold.
   procedure Solid_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tor is new Ricemath_Sections.Torsion (Real);
      use Tor;
      use Math;
      type Sizes is array (Positive range <>) of Long_Float;
      Ds : constant Sizes := [0.37, 1.0, 12.5];
      Ratios : constant Sizes := [1.0, 2.5, 1000.0];
      D, Wall, Di, L, J, Limit : Real;
      procedure Close (A, B : Real; K : Real := 8.0) is
      begin
         Assert (abs (A - B) <= K * Epsilon * abs B, "solid relation");
      end Close;
   begin
      for Size of Ds loop
         D := From_F64 (Size); Wall := D / 10.0; Di := D - 2.0 * Wall;
         --  The section polar moment is twice its centroidal ixx.
         Close (Torsion_Circle (D).Value,
                2.0 * (Pi / 64.0 * (D * D) * (D * D)));
         Close (Torsion_Hollow_Circle (D, Wall).Value,
                2.0 * (Pi / 16.0 * Wall * (D - Wall) * (D * D + Di * Di)));
         Close (Torsion_Ellipse (D, D).Value, Torsion_Circle (D).Value);
         Assert (Torsion_Equilateral_Triangle (D).Value <
                 Sqrt (3.0) * (D * D) * (D * D) / 48.0, "triangle polar bound");
         for Ratio of Ratios loop
            L := D * From_F64 (Ratio);
            Assert (Torsion_Ellipse (L, D).Value =
                    Torsion_Ellipse (D, L).Value, "ellipse symmetry");
            J := Torsion_Rectangle (L, D).Value;
            Limit := L * D * D * D / 3.0;
            Assert (J = Torsion_Rectangle (D, L).Value, "rectangle symmetry");
            Assert (J < Limit and Torsion_Rectangle (2.0 * L, D).Value > J,
                    "rectangle bound and monotonicity");
            if Ratio = 1000.0 then
               Assert (abs (J - Limit) <= 0.001 * Limit, "thin rectangle limit");
            end if;
         end loop;
      end loop;
   end Solid_Properties;
   generic
      type Real is digits <>;
   procedure Wall_Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given thin strips, when split or joined, then Bredt's formula and
   --  open-wall additivity agree with the independent Rust relations.
   procedure Wall_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tor is new Ricemath_Sections.Torsion (Real);
      use Tor;
      use Math;
      type Sizes is array (Positive range <>) of Long_Float;
      Rs : constant Sizes := [0.37, 1.0, 12.5];
      R, Wall, Length, Area, Closed, Open, Other : Real;
      procedure Close (A, B : Real; K : Real := 8.0) is
      begin
         Assert (abs (A - B) <= K * Epsilon * abs B, "wall relation");
      end Close;
   begin
      for Radius of Rs loop
         R := From_F64 (Radius); Wall := R / 100.0;
         Length := 2.0 * Pi * R; Area := Pi * R * R;
         Closed := Torsion_Thin_Wall_Closed (Area, [1 => (Length, Wall)]).Value;
         Close (Closed, 2.0 * Pi * R * R * R * Wall);
         Close (Torsion_Thin_Wall_Closed
                  (Area, [1 .. 2 => (Length / 2.0, Wall)]).Value, Closed);
         Open := Torsion_Thin_Wall_Open_Approx ([1 => (Length, Wall)]).Value;
         Close (Open, Length * Wall * Wall * Wall / 3.0, 4.0);
         Other := Torsion_Thin_Wall_Open_Approx ([1 => (R, Wall * 2.0)]).Value;
         Close (Torsion_Thin_Wall_Open_Approx
                  ([(Length, Wall), (R, Wall * 2.0)]).Value, Open + Other, 4.0);
      end loop;
   end Wall_Properties;
   procedure Solids_Float is new Solid_Properties (Float);
   procedure Solids_Long is new Solid_Properties (Long_Float);
   procedure Walls_Float is new Wall_Properties (Float);
   procedure Walls_Long is new Wall_Properties (Long_Float);
   generic
      type Real is digits <>;
   procedure Transform_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given section fixture moments, when principal axes are computed,
   --  then i1, i2 and theta meet each original fixture tolerance.
   procedure Transform_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tr is new Ricemath_Sections.Transform (Real);
      subtype Moments is Tr.Values.Moments;
      Suffix : constant String := (if Real'Digits = Float'Digits then "_f32" else "");
      Tab : constant Table := Read ("tests/fixtures/sections" & Suffix & ".tsv");
      Count : Natural := 0;
      function Number (Row : Positive; Name : String) return Real is
         V : Long_Float;
         Present : Boolean;
      begin
         Parse (Field (Tab, Row, Column (Tab, Name)), V, Present);
         Assert (Present, "missing section moment");
         return Real (V);
      end Number;
   begin
      for Row in 1 .. Row_Count (Tab) loop
         if Field (Tab, Row, 5) = "-" then
            declare
               M : constant Moments :=
                 (Number (Row, "ixx"), Number (Row, "iyy"), Number (Row, "ixy"));
               P : constant Tr.Values.Principal := Tr.Principal (M);
               Id : constant String := Field (Tab, Row, 1) & " " & Field (Tab, Row, 2) & Suffix;
            begin
               Count := Count + 1;
               Assert (Matches (Tab, Row, "i1", Long_Float (P.I1),
                                Long_Float (Real'Model_Epsilon)), "i1 " & Id);
               Assert (Matches (Tab, Row, "i2", Long_Float (P.I2),
                                Long_Float (Real'Model_Epsilon)), "i2 " & Id);
               --  The fixture marks indeterminate isotropic angles '*'.
               if Field (Tab, Row, Column (Tab, "theta")) /= "*" then
                  Assert (Matches (Tab, Row, "theta", Long_Float (P.Theta),
                                   Long_Float (Real'Model_Epsilon)), "theta " & Id);
               end if;
            end;
         end if;
      end loop;
      Assert (Row_Count (Tab) = 544 and Count > 0, "section replay coverage");
   end Transform_Replay;
   procedure Replay_Float is new Transform_Replay (Float);
   procedure Replay_Long is new Transform_Replay (Long_Float);
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_Float'Access, "Float transform fixture replay");
      Register_Routine (T, Replay_Long'Access, "Long_Float transform fixture replay");
      Register_Routine (T, Solids_Float'Access, "Float solid properties");
      Register_Routine (T, Solids_Long'Access, "Long_Float solid properties");
      Register_Routine (T, Walls_Float'Access, "Float wall properties");
      Register_Routine (T, Walls_Long'Access, "Long_Float wall properties");
      Register_Routine (T, Edges_Float'Access, "Float transform edges");
      Register_Routine (T, Edges_Long'Access, "Long_Float transform edges");
      Register_Routine (T, Test_Torsion_Float'Access, "Float torsion replay");
      Register_Routine (T, Test_Torsion_Long'Access, "Long_Float torsion replay");
      Register_Routine (T, Test_Transform_Float'Access, "Float transform");
      Register_Routine (T, Test_Transform_Long'Access, "Long_Float transform");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Torsion and transform");
   end Name;
end Ricemath_Torsion_Tests;
