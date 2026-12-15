with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ricemath_Fixture; use Ricemath_Fixture;
with Ricemath_Sections.Errors; use Ricemath_Sections.Errors;
with Ricemath_Sections.Plastic;

package body Polygon_Tests is
   generic
      type Real is digits <>;
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package P is new Ricemath_Sections.Plastic (Real);
      package G renames P.Geometry;
      use G;
      type Real_Array is array (Positive range <>) of Real;
      use type G.Values.Section;
      function Vertices (S : String) return Points is
         N : Natural := 0;
         Start : Positive := S'First;
         V : Long_Float;
         Present : Boolean;
      begin
         if S = "-" then
            return [1 .. 0 => (0.0, 0.0)];
         end if;
         for C of S loop
            if C = ',' then N := N + 1; end if;
         end loop;
         declare
            Result : Points (1 .. (N + 1) / 2);
         begin
            for I in 1 .. N + 1 loop
               declare
                  Stop : Natural := Ada.Strings.Fixed.Index (S, ",", Start);
               begin
                  if Stop = 0 then Stop := S'Last + 1; end if;
                  Parse (S (Start .. Stop - 1), V, Present);
                  if I mod 2 = 1 then Result ((I + 1) / 2).X := Real (V);
                  else Result (I / 2).Y := Real (V); end if;
                  Start := Stop + 1;
               end;
            end loop;
            return Result;
         end;
      end Vertices;
      procedure Error_Row (Want : String; Ok : Boolean; E : Error; N : Natural) is
      begin
         Assert (Ok = (Want = "-"), "success: " & Want);
         if not Ok then
            if Want = "TooFewVertices" then
               Assert (E.Kind = Too_Few_Vertices and then E.Count = N, Want);
            elsif Want = "ZeroArea" then Assert (E.Kind = Zero_Area, Want);
            elsif Want = "OutOfRange" then Assert (E.Kind = Out_Of_Range, Want);
            else
               Assert (E.Kind = Invalid_Input and then Image (E.Name) = "vertices"
                 and then Image (E.Reason) = "must be finite", Want);
            end if;
         end if;
      end Error_Row;
      procedure Replay (Plastic : Boolean) is
         Base : constant String := (if Plastic then "plastic" else "sections");
         Suffix : constant String := (if Real'Digits = Float'Digits then "_f32" else "");
         Tab : constant Table := Read ("tests/fixtures/" & Base & Suffix & ".tsv");
         Rows, Errors : Natural := 0;
      begin
         for R in 1 .. Row_Count (Tab) loop
            if Field (Tab, R, 1) = (if Plastic then "polygon_plastic" else "polygon") then
               declare
                  V : constant Points := Vertices (Field (Tab, R, 3));
                  S : constant Section_Result := Polygon (V);
                  Z : constant P.Plastic_Result := P.Polygon_Plastic (V);
                  Want : constant String := Field (Tab, R, 5);
                  procedure Match (Name : String; X : Real; Present : Boolean := True) is
                  begin
                     Assert (Matches (Tab, R, Name, Long_Float (X),
                       Long_Float (Real'Model_Epsilon), Present),
                       Field (Tab, R, 2) & Suffix & " " & Name);
                  end Match;
               begin
                  Rows := Rows + 1;
                  if Want /= "-" then Errors := Errors + 1; end if;
                  if Plastic then
                     Error_Row (Want, Z.Ok, Z.Fault, V'Length);
                     if Z.Ok then
                        Match ("zpx", Z.Value.Zpx); Match ("zpy", Z.Value.Zpy);
                        Match ("x_pna", Z.Value.X_Pna); Match ("y_pna", Z.Value.Y_Pna);
                     end if;
                  else
                     Error_Row (Want, S.Ok, S.Fault, V'Length);
                     if S.Ok then
                        Match ("area", S.Value.Area);
                        Match ("cx", S.Value.Cx);
                        Match ("cy", S.Value.Cy);
                        Match ("ixx", S.Value.Ixx);
                        Match ("iyy", S.Value.Iyy);
                        Match ("ixy", S.Value.Ixy);
                        Match ("polar", S.Value.Polar);
                        Match ("i1", S.Value.I1);
                        Match ("i2", S.Value.I2);
                        Match ("theta", S.Value.Theta);
                        Match ("rx", S.Value.Rx);
                        Match ("ry", S.Value.Ry);
                        Match ("r1", S.Value.R1);
                        Match ("r2", S.Value.R2);
                        Match ("c_left", S.Value.C_Left);
                        Match ("c_right", S.Value.C_Right);
                        Match ("c_bottom", S.Value.C_Bottom);
                        Match ("c_top", S.Value.C_Top);
                        Match ("zx_bottom", S.Value.Zx_Bottom);
                        Match ("zx_top", S.Value.Zx_Top);
                        Match ("zy_left", S.Value.Zy_Left);
                        Match ("zy_right", S.Value.Zy_Right);
                        Match ("zpx", 0.0, False); Match ("zpy", 0.0, False);
                     end if;
                  end if;
               end;
            end if;
         end loop;
         Assert (Rows = (if Plastic then 15 else 27), "all fixture rows");
         Assert (Errors = (if Plastic then 4 elsif Real'Digits = Float'Digits then 10 else 8),
                 "all fixture errors");
      end Replay;
      procedure Near (X, Y, Scale : Real; K : Long_Float := 64.0) is
      begin
         Assert (Within (Long_Float (X), Long_Float (Y), K,
           Long_Float (Real'Model_Epsilon), Long_Float (Scale)), "geometry property");
      end Near;
      procedure Properties is
         Ell : constant Points := [(0.0, 0.0), (3.0, 0.0), (3.0, 0.5),
                                   (0.5, 0.5), (0.5, 2.0), (0.0, 2.0)];
         V : Points (Ell'Range);
         S : constant Section_Result := Polygon (Ell);
         Z : constant P.Plastic_Result := P.Polygon_Plastic (Ell);
         M : Section_Result;
         Q : P.Plastic_Result;
      begin
         Assert (S.Ok and Z.Ok, "ell succeeds");
         for I in Ell'Range loop V (I) := Ell (Ell'Last + Ell'First - I); end loop;
         M := Polygon (V); Q := P.Polygon_Plastic (V);
         Assert (M.Ok and Q.Ok, "reverse succeeds");
         Near (M.Value.Area, S.Value.Area, S.Value.Area, 16.0);
         Near (M.Value.Ixy, S.Value.Ixy, S.Value.Polar, 16.0);
         Near (Q.Value.Zpx, Z.Value.Zpx, Z.Value.Zpx);
         Near (Q.Value.Zpy, Z.Value.Zpy, Z.Value.Zpy);
         Near (Q.Value.X_Pna, Z.Value.X_Pna, 3.0);
         Near (Q.Value.Y_Pna, Z.Value.Y_Pna, 2.0);
         Near (3.0 * Z.Value.Y_Pna, S.Value.Area / 2.0, S.Value.Area / 2.0);
         Near (1.0 + 0.5 * (Z.Value.X_Pna - 0.5), S.Value.Area / 2.0, S.Value.Area / 2.0);
         for I in Ell'Range loop V (I) := (Ell (I).X + 16.0, Ell (I).Y - 8.0); end loop;
         M := Polygon (V);
         Near (M.Value.Cx, S.Value.Cx + 16.0, abs M.Value.Cx, 8.0);
         Near (M.Value.Cy, S.Value.Cy - 8.0, abs M.Value.Cy, 8.0);
         M.Value.Cx := S.Value.Cx; M.Value.Cy := S.Value.Cy;
         Assert (M.Value = S.Value, "translation changes only centroid");
         for Angle of Real_Array'(0.3, 1.1, 2.0) loop
            for I in Ell'Range loop
               V (I) := (Math.Cos (Angle) * Ell (I).X - Math.Sin (Angle) * Ell (I).Y,
                         Math.Sin (Angle) * Ell (I).X + Math.Cos (Angle) * Ell (I).Y);
            end loop;
            M := Polygon (V);
            Near (M.Value.Area, S.Value.Area, S.Value.Area);
            Near (M.Value.I1, S.Value.I1, S.Value.I1);
            Near (M.Value.I2, S.Value.I2, S.Value.I1);
            Near (M.Value.Polar, S.Value.Polar, S.Value.Polar);
         end loop;
         V (1 .. 4) := [(0.0, 0.0), (3.0, 0.0), (3.0, 1.5), (0.0, 1.5)];
         M := Polygon (V (1 .. 4)); Q := P.Polygon_Plastic (V (1 .. 4));
         Near (M.Value.Area, 3.0 * 1.5, 4.5);
         Near (M.Value.Ixx, 3.0 * 1.5**3 / 12.0, M.Value.Ixx);
         Near (M.Value.Iyy, 1.5 * 3.0**3 / 12.0, M.Value.Iyy);
         Assert (not M.Value.Zpx.Present and not M.Value.Zpy.Present, "no plastic fields");
         Near (Q.Value.Zpx, 3.0 * 1.5**2 / 4.0, Q.Value.Zpx);
         Near (Q.Value.Zpy, 1.5 * 3.0**2 / 4.0, Q.Value.Zpy);
         Near (Q.Value.X_Pna, 1.5, 3.0); Near (Q.Value.Y_Pna, 0.75, 1.5);
      end Properties;
   begin
      Replay (False); Replay (True); Properties;
   end Check;
   procedure Check_Float is new Check (Float);
   procedure Check_Long is new Check (Long_Float);
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Float'Access, "polygon/plastic Float fixtures and properties");
      Register_Routine (T, Check_Long'Access, "polygon/plastic Long_Float fixtures and properties");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("polygon and plastic");
   end Name;
end Polygon_Tests;
