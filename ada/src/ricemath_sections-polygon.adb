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
         if S.Ixx >= S.Iyy then
            S.I1 := S.Ixx;
            S.I2 := S.Iyy;
            S.Theta := 0.0;
         else
            S.I1 := S.Iyy;
            S.I2 := S.Ixx;
            S.Theta := Pi * Half;
         end if;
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
      procedure Check (Name : String; X : Real; Positive : Boolean := True) is
      begin
         if not Failed
           and then (not Is_Finite (X)
                     or else (Positive and then X < Min_Positive))
         then
            Failed := True;
            E := (Kind => Out_Of_Range, Field => To_Text (Name));
         end if;
      end Check;
   begin
      S.Area := L.Area;
      Check ("area", S.Area);
      S.Ixx := L.Ixx;
      Check ("ixx", S.Ixx);
      S.Iyy := L.Iyy;
      Check ("iyy", S.Iyy);
      S.Ixy := L.Ixy;
      Check ("ixy", S.Ixy, False);
      S.Polar := S.Ixx + S.Iyy;
      Check ("polar", S.Polar);
      if Failed then
         return (Ok => False, Fault => E);
      end if;
      Principal (S);
      Check ("i1", S.I1);
      if not (S.I2 > 0.0) then
         S.I2 := 0.0;
      end if;
      S.C_Left := L.Cx - L.X_Min;
      Check ("c_left", S.C_Left);
      S.C_Right := L.X_Max - L.Cx;
      Check ("c_right", S.C_Right);
      S.C_Bottom := L.Cy - L.Y_Min;
      Check ("c_bottom", S.C_Bottom);
      S.C_Top := L.Y_Max - L.Cy;
      Check ("c_top", S.C_Top);
      S.Cx := L.Ox + L.Cx;
      Check ("cx", S.Cx, False);
      S.Cy := L.Oy + L.Cy;
      Check ("cy", S.Cy, False);
      if Failed then
         return (Ok => False, Fault => E);
      end if;
      S.Rx := Sqrt (S.Ixx / S.Area);
      Check ("rx", S.Rx);
      S.Ry := Sqrt (S.Iyy / S.Area);
      Check ("ry", S.Ry);
      S.R1 := Sqrt (S.I1 / S.Area);
      Check ("r1", S.R1);
      S.R2 := Sqrt (S.I2 / S.Area);
      S.Zx_Bottom := S.Ixx / S.C_Bottom;
      Check ("zx_bottom", S.Zx_Bottom);
      S.Zx_Top := S.Ixx / S.C_Top;
      Check ("zx_top", S.Zx_Top);
      S.Zy_Left := S.Iyy / S.C_Left;
      Check ("zy_left", S.Zy_Left);
      S.Zy_Right := S.Iyy / S.C_Right;
      Check ("zy_right", S.Zy_Right);
      if Failed then
         return (Ok => False, Fault => E);
      end if;
      return (Ok => True, Fault => E, Value => S);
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
              (Ok    => False,
               Fault =>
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
