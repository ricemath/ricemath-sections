with Ricemath_Sections.Errors;
with Ricemath_Sections.Transform;

package body Ricemath_Sections.Assembly is
   package Values renames Shapes.Geometry.Values;
   package Math renames Shapes.Geometry.Math;
   package Transforms is new Ricemath_Sections.Transform (Real);
   use Ricemath_Sections.Errors;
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
         S.Theta := (if S.Theta <= -(Pi * Half) then Pi * Half else S.Theta);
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
   function Composite (Items : Parts) return Section_Result is
      L                       : Local;
      Sx, Sy, Sxx, Syy, Sxy   : Real := 0.0;
      First                   : Boolean := True;
      C, S, Gx, Gy, Px, Py, A : Real;
      M                       : Transforms.Values.Moments;
      type Pair is array (1 .. 2) of Real;
      procedure Cover (X, Y : Real) is
         U  : constant Real := C * X - S * Y;
         V  : constant Real := S * X + C * Y;
         Xp : constant Real := (Gx + U) - L.Ox;
         Yp : constant Real := (Gy + V) - L.Oy;
      begin
         L.X_Min := Real'Min (L.X_Min, Xp);
         L.X_Max := Real'Max (L.X_Max, Xp);
         L.Y_Min := Real'Min (L.Y_Min, Yp);
         L.Y_Max := Real'Max (L.Y_Max, Yp);
      end Cover;
      function Bad (Name : String) return Section_Result is
      begin
         return
           (False,
            (Invalid_Input, To_Text (Name), To_Text ("must be finite")));
      end Bad;
   begin
      L.X_Min := Real'Last;
      L.X_Max := -Real'Last;
      L.Y_Min := Real'Last;
      L.Y_Max := -Real'Last;
      for P of Items loop
         if not Is_Finite (P.Dx) then
            return Bad ("dx");
         end if;
         if not Is_Finite (P.Dy) then
            return Bad ("dy");
         end if;
         if not Is_Finite (P.Angle) then
            return Bad ("angle");
         end if;
         if not Is_Finite (P.Weight) or else P.Weight = 0.0 then
            return
              (False,
               (Invalid_Input,
                To_Text ("weight"),
                To_Text ("must be finite and not 0")));
         end if;
         C := Cos (P.Angle);
         S := Sin (P.Angle);
         Gx := P.Dx + (C * P.Value.Cx - S * P.Value.Cy);
         Gy := P.Dy + (S * P.Value.Cx + C * P.Value.Cy);
         if First then
            L.Ox := Gx;
            L.Oy := Gy;
            First := False;
         end if;
         Px := Gx - L.Ox;
         Py := Gy - L.Oy;
         M :=
           Transforms.Rotate
             (Transforms.Values.Moments'
                (P.Value.Ixx, P.Value.Iyy, P.Value.Ixy),
              -P.Angle);
         A := P.Weight * P.Value.Area;
         L.Area := L.Area + A;
         Sx := Sx + A * Px;
         Sy := Sy + A * Py;
         Sxx := Sxx + P.Weight * M.Ixx + A * Py * Py;
         Syy := Syy + P.Weight * M.Iyy + A * Px * Px;
         Sxy := Sxy + P.Weight * M.Ixy + A * Px * Py;
         if P.Weight > 0.0 then
            --  Cover the four corners in the caller's frame.
            Gx := P.Dx;
            Gy := P.Dy;
            for X of
              Pair'(P.Value.Cx - P.Value.C_Left, P.Value.Cx + P.Value.C_Right)
            loop
               for Y of
                 Pair'
                   (P.Value.Cy - P.Value.C_Bottom, P.Value.Cy + P.Value.C_Top)
               loop
                  Cover (X, Y);
               end loop;
            end loop;
         end if;
      end loop;
      if Items'Length = 0 or else L.Area <= 0.0 then
         return (False, (Kind => Zero_Area));
      end if;
      if not Is_Finite (L.Area) then
         return (False, (Out_Of_Range, To_Text ("area")));
      end if;
      L.Cx := Sx / L.Area;
      L.Cy := Sy / L.Area;
      L.Ixx := Sxx - L.Area * L.Cy * L.Cy;
      L.Iyy := Syy - L.Area * L.Cx * L.Cx;
      L.Ixy := Sxy - L.Area * L.Cx * L.Cy;
      return Finish (L);
   end Composite;
end Ricemath_Sections.Assembly;
