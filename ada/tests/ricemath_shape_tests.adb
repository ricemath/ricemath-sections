with AUnit.Assertions;
with Ricemath_Fixture;
with Ricemath_Sections.Errors;
with Ricemath_Sections.Assembly;

--  Replays the plain shape rows of tests/fixtures/sections*.tsv (Ada reads the
--  generated file; no value is typed here) at the row tolerance k of the file.
package body Ricemath_Shape_Tests is
   use AUnit.Assertions;
   use Ricemath_Fixture;
   use Ricemath_Sections.Errors;

   generic
      type Real is digits <>;
   procedure Replay (Path : String);
   procedure Replay (Path : String) is
      package A is new Ricemath_Sections.Assembly (Real);
      package F renames A.Shapes;
      use F;
      type Reals is array (1 .. 6) of Real;
      Tab   : constant Table := Read (Path);
      Eps   : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Count : Natural := 0;
      Composite_Count : Natural := 0;

      function Is_Shape (Item : String) return Boolean is
        (Item in "rectangle" | "circle" | "hollow_circle" | "hollow_rectangle"
         | "ellipse" | "hollow_ellipse" | "triangle" | "trapezoid"
         | "regular_polygon" | "i_shape" | "i_shape_symmetric" | "channel"
         | "tee" | "angle" | "z_shape" | "circular_sector" | "circular_segment"
         | "semicircle" | "composite");

      function Run (Item : String; P : Reals) return Section_Result is
      begin
         if Item = "rectangle" then
            return Rectangle (P (1), P (2));
         elsif Item = "circle" then
            return Circle (P (1));
         elsif Item = "hollow_circle" then
            return Hollow_Circle (P (1), P (2));
         elsif Item = "hollow_rectangle" then
            return Hollow_Rectangle (P (1), P (2), P (3));
         elsif Item = "ellipse" then
            return Ellipse (P (1), P (2));
         elsif Item = "hollow_ellipse" then
            return Hollow_Ellipse (P (1), P (2), P (3), P (4));
         elsif Item = "triangle" then
            return Triangle (P (1), P (2), P (3));
         elsif Item = "trapezoid" then
            return Trapezoid (P (1), P (2), P (3));
         elsif Item = "regular_polygon" then
            return Regular_Polygon (Positive (Real'Max (1.0, P (1))), P (2));
         elsif Item = "i_shape" then
            return IShape (P (1), P (2), P (3), P (4), P (5), P (6));
         elsif Item = "i_shape_symmetric" then
            return IShape_Symmetric (P (1), P (2), P (3), P (4));
         elsif Item = "channel" then
            return Channel (P (1), P (2), P (3), P (4));
         elsif Item = "tee" then
            return Tee (P (1), P (2), P (3), P (4));
         elsif Item = "circular_sector" then
            return Circular_Sector (P (1), P (2));
         elsif Item = "circular_segment" then
            return Circular_Segment (P (1), P (2));
         elsif Item = "semicircle" then
            return Semicircle (P (1));
         elsif Item = "angle" then
            return Angle (P (1), P (2), P (3));
         else
            return Z_Shape (P (1), P (2), P (3), P (4));
         end if;
      end Run;

      function Composite_Row (Text : String) return Section_Result is
         Count : Positive := 1;
      begin
         if Text = "-" then return A.Composite ([]); end if;
         for Ch of Text loop
            if Ch = ',' then Count := Count + 1; end if;
         end loop;
         declare
            Parts : A.Parts (1 .. Count / 6);
            Start : Positive := Text'First;
            Slot : Natural := 0;
            P : Reals;
            Failed : Boolean := False;
            Fault : Ricemath_Sections.Errors.Error;
            procedure Take (Last : Natural) is
               V : Long_Float;
               Present : Boolean;
            begin
               Parse (Text (Start .. Last), V, Present);
               Assert (Present, "composite parameter");
               Slot := Slot + 1;
               P ((Slot - 1) mod 6 + 1) := Real (V);
               if Slot mod 6 = 0 then
                  declare
                     R : constant Section_Result := F.Rectangle (P (1), P (2));
                  begin
                     if not R.Ok then
                        Failed := True;
                        Fault := R.Fault;
                     else
                        Parts (Slot / 6) := (R.Value, P (3), P (4), P (5), P (6));
                     end if;
                  end;
               end if;
            end Take;
         begin
            for I in Text'Range loop
               if Text (I) = ',' then Take (I - 1); Start := I + 1; end if;
            end loop;
            Take (Text'Last);
            if Failed then return (False, Fault); end if;
            return A.Composite (Parts);
         end;
      end Composite_Row;

      --  A number of the file; nan, inf and -inf are words of the file.
      function Num (Text : String) return Real is
         V : Long_Float;
         P : Boolean;
      begin
         Parse (Text, V, P);
         return Real (V);
      end Num;

      --  The comma-separated params of a row.
      function Params (Text : String) return Reals is
         Result : Reals := [others => 1.0];
         Start  : Positive := Text'First;
         Slot   : Positive := 1;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               Result (Slot) := Num (Text (Start .. I - 1));
               Slot := Slot + 1;
               Start := I + 1;
            end if;
         end loop;
         Result (Slot) := Num (Text (Start .. Text'Last));
         return Result;
      end Params;
   begin
      for Row in 1 .. Row_Count (Tab) loop
         declare
            Item  : constant String := Field (Tab, Row, 1);
            Error : constant String := Field (Tab, Row, Column (Tab, "error"));
         begin
            if Is_Shape (Item) then
               declare
                  R : constant Section_Result :=
                    (if Item = "composite" then Composite_Row (Field (Tab, Row, 3))
                     else Run (Item, Params (Field (Tab, Row, 3))));
                  V : Long_Float;
                  P : Boolean;
               begin
                  if Error = "-" then
                     Assert (R.Ok, Path & Row'Image & " " & Item & " result");
                     for C in 6 .. Column (Tab, "k") - 1 loop
                        declare
                           Name : constant String := Field_Name (Tab, C);
                           S    : constant F.Geometry.Values.Section := R.Value;
                           Got  : constant Long_Float :=
                             Long_Float
                               (if Name = "area" then S.Area
                                elsif Name = "cx" then S.Cx
                                elsif Name = "cy" then S.Cy
                                elsif Name = "ixx" then S.Ixx
                                elsif Name = "iyy" then S.Iyy
                                elsif Name = "ixy" then S.Ixy
                                elsif Name = "polar" then S.Polar
                                elsif Name = "i1" then S.I1
                                elsif Name = "i2" then S.I2
                                elsif Name = "theta" then S.Theta
                                elsif Name = "rx" then S.Rx
                                elsif Name = "ry" then S.Ry
                                elsif Name = "r1" then S.R1
                                elsif Name = "r2" then S.R2
                                elsif Name = "c_left" then S.C_Left
                                elsif Name = "c_right" then S.C_Right
                                elsif Name = "c_bottom" then S.C_Bottom
                                elsif Name = "c_top" then S.C_Top
                                elsif Name = "zx_bottom" then S.Zx_Bottom
                                elsif Name = "zx_top" then S.Zx_Top
                                elsif Name = "zy_left" then S.Zy_Left
                                else S.Zy_Right);
                        begin
                           --  Plastic moduli are absent in Ada.
                           if Name /= "zpx" and then Name /= "zpy" then
                              Parse (Field (Tab, Row, C), V, P);
                              Assert (Matches (Tab, Row, Name, Got, Eps, P),
                                      Path & Row'Image & " " & Item & " " & Name);
                           end if;
                        end;
                     end loop;
                  elsif Error = "ZeroArea" then
                     Assert (not R.Ok and then R.Fault.Kind = Zero_Area,
                             Path & Row'Image & " " & Item & " zero area");
                  elsif Error = "OutOfRange" then
                     Assert (not R.Ok and then R.Fault.Kind = Out_Of_Range,
                             Path & Row'Image & " " & Item & " out of range");
                  else
                     Assert (not R.Ok and then R.Fault.Kind = Invalid_Input,
                             Path & Row'Image & " " & Item & " invalid input");
                     Assert (Error = "InvalidInput:" & Image (R.Fault.Name),
                             Path & Row'Image & " " & Item & " " & Error);
                  end if;
                  Count := Count + 1;
                  if Item = "composite" then Composite_Count := Composite_Count + 1; end if;
               end;
            end if;
         end;
      end loop;
      Assert (Count > 100, "shape rows replayed: " & Path);
      Assert (Composite_Count = 22, "all composite rows replayed: " & Path);
   end Replay;

   --  Given weighted parts, when combined, then errors and hole bounds follow
   --  the section contract, including arrays whose lower bound is not zero.
   generic
      type Real is digits <>;
   procedure Composite_Edges;
   procedure Composite_Edges is
      package A is new Ricemath_Sections.Assembly (Real);
      Solid : constant A.Section_Result := A.Shapes.Rectangle (2.0, 3.0);
      P : A.Parts (7 .. 8) := [others => (Value => Solid.Value, others => <>)];
      R : A.Section_Result;
      V : Long_Float;
      Present : Boolean;
   begin
      R := A.Composite ([]);
      Assert (not R.Ok and then R.Fault.Kind = Zero_Area, "empty composite");
      P (7).Weight := -1.0;
      P (8).Weight := 2.0;
      R := A.Composite (P);
      Assert (R.Ok and then R.Value.Area = Solid.Value.Area,
              "hole before positive part, nonzero array bound");
      Assert (R.Value.C_Left = Solid.Value.C_Left and then
              R.Value.C_Top = Solid.Value.C_Top,
              "positive parts define bounds");
      Assert (not R.Value.Zpx.Present and then not R.Value.Zpy.Present,
              "composite plastic moduli absent");
      P (8).Weight := -1.0;
      R := A.Composite (P);
      Assert (not R.Ok and then R.Fault.Kind = Zero_Area, "negative area");
      P (7).Weight := 1.0;
      P (8).Weight := 1.0;
      Parse ("nan", V, Present);
      Assert (Present, "NaN input parsed");
      P (7).Dy := Real (V);
      R := A.Composite (P);
      Assert (not R.Ok and then R.Fault.Kind = Invalid_Input and then
              Image (R.Fault.Name) = "dy", "nonfinite dy");
   end Composite_Edges;

   procedure References (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Replay (Float);
      procedure Double is new Replay (Long_Float);
      procedure Single_Edges is new Composite_Edges (Float);
      procedure Double_Edges is new Composite_Edges (Long_Float);
   begin
      Single ("tests/fixtures/sections_f32.tsv");
      Double ("tests/fixtures/sections.tsv");
      Single_Edges;
      Double_Edges;
   end References;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, References'Access, "plain shape reference rows and invalid inputs");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("shapes");
   end Name;
end Ricemath_Shape_Tests;
