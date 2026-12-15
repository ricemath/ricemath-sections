with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Sections.Errors;
with Ricemath_Sections.Plastic;
with Ricemath_Sections.Torsion;
with Ricemath_Sections.Transform;
procedure Sections_Example with
  SPARK_Mode => Off  --  The example computes floating point geometry.
is
   package P is new Ricemath_Sections.Plastic (Long_Float);
   package G renames P.Geometry;
   package T is new Ricemath_Sections.Torsion (Long_Float);
   package X is new Ricemath_Sections.Transform (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   Vertices : constant P.Points := [(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0)];
   S : constant G.Section_Result := G.Polygon (Vertices);
   Z : constant P.Plastic_Result := P.Polygon_Plastic (Vertices);
   J : constant T.Torsion_Result := T.Torsion_Rectangle (4.0, 6.0);
   M : constant X.Values.Moments := X.Shift ((72.0, 32.0, 0.0), 24.0, 1.0, 0.0);
   R : constant X.Values.Principal := X.Principal (X.Rotate (M, 0.0));
   Bad : constant T.Torsion_Result := T.Torsion_Circle (-1.0);
   procedure Show (Label_Text : String; Value : Long_Float) is
   begin
      Put (Label_Text & "="); Numbers.Put (Value, Fore => 1, Aft => 3, Exp => 0);
      New_Line;
   end Show;
begin
   if S.Ok and then Z.Ok and then J.Ok then
      Show ("area", S.Value.Area);
      Show ("zpx", Z.Value.Zpx);
      Show ("j", J.Value);
      Show ("i1", R.I1);
   end if;
   if not Bad.Ok then Put_Line (Ricemath_Sections.Errors.Message (Bad.Fault)); end if;
end Sections_Example;
