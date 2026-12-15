package body Ricemath_Sections.Polygon is
   use Errors;
   use Math;
   type Local is record
      Ox, Oy, Area, Cx, Cy, Ixx, Iyy, Ixy : Real := 0.0;
      X_Min, X_Max, Y_Min, Y_Max          : Real := 0.0;
   end record;
   procedure Principal (S : in out Values.Section) is
      Mean, R : Real;
   begin
      if S.Ixy = 0.0 then
         S.I1 := Real'Max (S.Ixx, S.Iyy);
         S.I2 := Real'Min (S.Ixx, S.Iyy);
         S.Theta := (if S.Ixx >= S.Iyy then 0.0 else Pi * Half);
      else
         Mean := (S.Ixx + S.Iyy) * Half;
         R := Hypot ((S.Ixx - S.Iyy) * Half, S.Ixy);
         S.Theta := Atan2 (-(S.Ixy + S.Ixy), S.Ixx - S.Iyy) * Half;
         if S.Theta <= -(Pi * Half) then
            S.Theta := Pi * Half;
         end if;
         S.I1 := Mean + R;
         S.I2 := Mean - R;
      end if;
   end Principal;
   function Finish (L : Local) return Section_Result is
      S      : Values.Section;
      E      : Error;
      Failed : Boolean := False;
      function Check
        (Name : String; X : Real; Positive : Boolean := True) return Real is
      begin
         if not Failed
           and then (not Is_Finite (X)
                     or else (Positive and then X < Min_Positive))
         then
            Failed := True;
            E := (Out_Of_Range, To_Text (Name));
         end if;
         return X;
      end Check;
   begin
      S.Area := Check ("area", L.Area);
      S.Ixx := Check ("ixx", L.Ixx);
      S.Iyy := Check ("iyy", L.Iyy);
      S.Ixy := Check ("ixy", L.Ixy, False);
      S.Polar := Check ("polar", S.Ixx + S.Iyy);
      if Failed then
         return (False, E);
      end if;
      Principal (S);
      S.I1 := Check ("i1", S.I1);
      S.I2 := (if S.I2 > 0.0 then S.I2 else 0.0);
      S.C_Left := Check ("c_left", L.Cx - L.X_Min);
      S.C_Right := Check ("c_right", L.X_Max - L.Cx);
      S.C_Bottom := Check ("c_bottom", L.Cy - L.Y_Min);
      S.C_Top := Check ("c_top", L.Y_Max - L.Cy);
      S.Cx := Check ("cx", L.Ox + L.Cx, False);
      S.Cy := Check ("cy", L.Oy + L.Cy, False);
      if Failed then
         return (False, E);
      end if;
      S.Rx := Check ("rx", Sqrt (S.Ixx / S.Area));
      S.Ry := Check ("ry", Sqrt (S.Iyy / S.Area));
      S.R1 := Check ("r1", Sqrt (S.I1 / S.Area));
      S.R2 := Sqrt (S.I2 / S.Area);
      S.Zx_Bottom := Check ("zx_bottom", S.Ixx / S.C_Bottom);
      S.Zx_Top := Check ("zx_top", S.Ixx / S.C_Top);
      S.Zy_Left := Check ("zy_left", S.Iyy / S.C_Left);
      S.Zy_Right := Check ("zy_right", S.Iyy / S.C_Right);
      return (if Failed then (False, E) else (True, E, S));
   end Finish;
   function Polygon (Vertices : Points) return Section_Result is
      L                        : Local;
      A, Sx, Sy, Sxx, Syy, Sxy : Real := 0.0;
      X0, Y0, X1, Y1, Cr       : Real;
      J                        : Natural;
   begin
      if Vertices'Length < 3 then
         return (Ok => False, Fault => (Too_Few_Vertices, Vertices'Length));
      end if;
      for V of Vertices loop
         if not Is_Finite (V.X) or else not Is_Finite (V.Y) then
            return
              (False,
               (Invalid_Input,
                To_Text ("vertices"),
                To_Text ("must be finite")));
         end if;
      end loop;
      L.Ox := Vertices (Vertices'First).X;
      L.Oy := Vertices (Vertices'First).Y;
      for I in Vertices'Range loop
         J := (if I = Vertices'Last then Vertices'First else I + 1);
         X0 := Vertices (I).X - L.Ox;
         Y0 := Vertices (I).Y - L.Oy;
         X1 := Vertices (J).X - L.Ox;
         Y1 := Vertices (J).Y - L.Oy;
         Cr := X0 * Y1 - X1 * Y0;
         A := A + Cr;
         Sx := Sx + Cr * (X0 + X1);
         Sy := Sy + Cr * (Y0 + Y1);
         Sxx := Sxx + Cr * (Y0 * Y0 + Y0 * Y1 + Y1 * Y1);
         Syy := Syy + Cr * (X0 * X0 + X0 * X1 + X1 * X1);
         Sxy := Sxy + Cr * (X0 * Y1 + 2.0 * X0 * Y0 + 2.0 * X1 * Y1 + X1 * Y0);
         L.X_Min := Real'Min (L.X_Min, X0);
         L.X_Max := Real'Max (L.X_Max, X0);
         L.Y_Min := Real'Min (L.Y_Min, Y0);
         L.Y_Max := Real'Max (L.Y_Max, Y0);
      end loop;
      A := A / 2.0;
      Sx := Sx / 6.0;
      Sy := Sy / 6.0;
      Sxx := Sxx / 12.0;
      Syy := Syy / 12.0;
      Sxy := Sxy / 24.0;
      if A = 0.0 then
         return (Ok => False, Fault => (Kind => Zero_Area));
      end if;
      if A < 0.0 then
         A := -A;
         Sx := -Sx;
         Sy := -Sy;
         Sxx := -Sxx;
         Syy := -Syy;
         Sxy := -Sxy;
      end if;
      L.Area := A;
      L.Cx := Sx / A;
      L.Cy := Sy / A;
      L.Ixx := Sxx - A * L.Cy * L.Cy;
      L.Iyy := Syy - A * L.Cx * L.Cx;
      L.Ixy := Sxy - A * L.Cx * L.Cy;
      return Finish (L);
   end Polygon;
end Ricemath_Sections.Polygon;
