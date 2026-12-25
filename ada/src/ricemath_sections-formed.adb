with Ricemath_Sections.Errors;

package body Ricemath_Sections.Formed is
   use Ricemath_Sections.Errors;
   use Geometry;
   use Geometry.Math;
   package Values renames Geometry.Values;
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
   type Root is record
      X, Y, Sx, Sy : Real;
   end record;
   type Roots is array (Positive range <>) of Root;
   type Rectangle is record
      X, Y, W, H : Real;
   end record;
   type Rectangles is array (Positive range <>) of Rectangle;

   function Invalid (Name : String) return Section_Result is
   begin
      return
        (False,
         (Invalid_Input,
          To_Text (Name),
          To_Text ("dimension or clear run is invalid")));
   end Invalid;

   function Valid (X : Real) return Boolean is
   begin
      return Is_Finite (X) and then X > 0.0;
   end Valid;

   function Dimensions
     (D, B, T, W : Real; Tee : Boolean := False) return Section_Result is
   begin
      if not Valid (D) then
         return Invalid ("depth");
      elsif not Valid (B) then
         return Invalid ("flange_width");
      elsif not Valid (T) or else T >= D / (if Tee then 1.0 else 2.0) then
         return Invalid ("flange_thickness");
      elsif not Valid (W) or else W >= B then
         return Invalid ("web_thickness");
      end if;
      return (True, (Kind => Zero_Area), others => <>);
   end Dimensions;

   function Base (Parts : Rectangles; B, D : Real) return Section_Result is
      L       : Local;
      A, X, Y : Real;
   begin
      for P of Parts loop
         A := P.W * P.H;
         L.Area := L.Area + A;
         L.Cx := L.Cx + A * (P.X + P.W / 2.0);
         L.Cy := L.Cy + A * (P.Y + P.H / 2.0);
      end loop;
      L.Cx := L.Cx / L.Area;
      L.Cy := L.Cy / L.Area;
      for P of Parts loop
         A := P.W * P.H;
         X := P.X + P.W / 2.0 - L.Cx;
         Y := P.Y + P.H / 2.0 - L.Cy;
         L.Ixx := L.Ixx + A * P.H * P.H / 12.0 + A * Y * Y;
         L.Iyy := L.Iyy + A * P.W * P.W / 12.0 + A * X * X;
         L.Ixy := L.Ixy + A * X * Y;
      end loop;
      L.X_Max := B;
      L.Y_Max := D;
      return Finish (L);
   end Base;

   function Add_Roots
     (S : Section_Result; R : Real; Corners : Roots) return Section_Result
   is
      L                    : Local;
      A                    : constant Real := 1.0 - Pi / 4.0;
      Area                 : constant Real := A * R * R;
      Q                    : constant Real := R * (1.0 - 1.0 / (6.0 * A));
      R4                   : constant Real := R * R * R * R;
      J                    : constant Real :=
        R4 * (1.0 / 3.0 - Pi / 16.0 - 1.0 / (36.0 * A));
      K                    : constant Real :=
        R4 * (1.0 / 8.0 - 1.0 / (36.0 * A));
      Mx, My, Dx, Dy, X, Y : Real := 0.0;
   begin
      if not S.Ok or else R = 0.0 then
         return S;
      end if;
      L.Area := S.Value.Area;
      for P of Corners loop
         L.Area := L.Area + Area;
         Mx := Mx + Area * (P.X + P.Sx * Q - S.Value.Cx);
         My := My + Area * (P.Y + P.Sy * Q - S.Value.Cy);
      end loop;
      Dx := Mx / L.Area;
      Dy := My / L.Area;
      L.Cx := S.Value.Cx + Dx;
      L.Cy := S.Value.Cy + Dy;
      L.Ixx := S.Value.Ixx + S.Value.Area * Dy * Dy;
      L.Iyy := S.Value.Iyy + S.Value.Area * Dx * Dx;
      L.Ixy := S.Value.Ixy + S.Value.Area * Dx * Dy;
      for P of Corners loop
         X := P.X + P.Sx * Q - L.Cx;
         Y := P.Y + P.Sy * Q - L.Cy;
         L.Ixx := L.Ixx + J + Area * Y * Y;
         L.Iyy := L.Iyy + J + Area * X * X;
         L.Ixy := L.Ixy + P.Sx * P.Sy * K + Area * X * Y;
      end loop;
      L.X_Max := S.Value.C_Left + S.Value.C_Right;
      L.Y_Max := S.Value.C_Bottom + S.Value.C_Top;
      return Finish (L);
   end Add_Roots;

   function Radius_Valid (R, X, Y : Real) return Boolean is
   begin
      return Is_Finite (R) and then R >= 0.0 and then R < X and then R < Y;
   end Radius_Valid;

   function Channel_Filleted
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Root_Radius : Real)
      return Section_Result
   is
      D : constant Real := Depth;
      B : constant Real := Flange_Width;
      T : constant Real := Flange_Thickness;
      W : constant Real := Web_Thickness;
      E : constant Section_Result := Dimensions (D, B, T, W);
   begin
      if not E.Ok then
         return E;
      elsif not Radius_Valid (Root_Radius, B - W, (D - 2.0 * T) / 2.0) then
         return Invalid ("root_radius");
      end if;
      return
        Add_Roots
          (Base
             ([(0.0, 0.0, B, T), (0.0, D - T, B, T), (0.0, T, W, D - 2.0 * T)],
              B,
              D),
           Root_Radius,
           [(W, T, 1.0, 1.0), (W, D - T, 1.0, -1.0)]);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Channel_Filleted;

   function Tee_Filleted
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Root_Radius : Real)
      return Section_Result
   is
      D : constant Real := Depth;
      B : constant Real := Flange_Width;
      T : constant Real := Flange_Thickness;
      W : constant Real := Web_Thickness;
      E : constant Section_Result := Dimensions (D, B, T, W, True);
      X : constant Real := (B - W) / 2.0;
   begin
      if not E.Ok then
         return E;
      elsif not Radius_Valid (Root_Radius, X, D - T) then
         return Invalid ("root_radius");
      end if;
      return
        Add_Roots
          (Base ([(0.0, D - T, B, T), (X, 0.0, W, D - T)], B, D),
           Root_Radius,
           [(X, D - T, -1.0, -1.0), (X + W, D - T, 1.0, -1.0)]);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Tee_Filleted;

   function Angle_Filleted
     (Leg_X, Leg_Y, Thickness, Root_Radius : Real) return Section_Result
   is
      T : constant Real := Thickness;
   begin
      if not Valid (Leg_X) then
         return Invalid ("leg_x");
      elsif not Valid (Leg_Y) then
         return Invalid ("leg_y");
      elsif not Valid (T) or else T >= Real'Min (Leg_X, Leg_Y) then
         return Invalid ("thickness");
      elsif not Radius_Valid (Root_Radius, Leg_X - T, Leg_Y - T) then
         return Invalid ("root_radius");
      end if;
      return
        Add_Roots
          (Base ([(0.0, 0.0, Leg_X, T), (0.0, T, T, Leg_Y - T)], Leg_X, Leg_Y),
           Root_Radius,
           [1 => (T, T, 1.0, 1.0)]);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Angle_Filleted;

   function Angle_Equal (Leg, Thickness : Real) return Section_Result is
      T : constant Real := Thickness;
   begin
      if not Valid (Leg) then
         return Invalid ("leg");
      elsif not Valid (T) or else T >= Leg then
         return Invalid ("thickness");
      end if;
      return Base ([(0.0, 0.0, Leg, T), (0.0, T, T, Leg - T)], Leg, Leg);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Angle_Equal;

   function Tapered
     (D, B, T, W, Slope : Real; I_Shape : Boolean) return Section_Result
   is
      E   : constant Section_Result := Dimensions (D, B, T, W);
      Run : constant Real := (B - W) / (if I_Shape then 2.0 else 1.0);
      R   : Real;
   begin
      if not E.Ok then
         return E;
      elsif not Is_Finite (Slope) or else Slope < 0.0 then
         return Invalid ("slope");
      end if;
      R := T + Slope * Run;
      if not Is_Finite (R) or else R >= D / 2.0 then
         return Invalid ("slope");
      end if;
      if I_Shape then
         return
           Geometry.Polygon
             ([(0.0, 0.0),
               (B, 0.0),
               (B, T),
               (B - Run, R),
               (B - Run, D - R),
               (B, D - T),
               (B, D),
               (0.0, D),
               (0.0, D - T),
               (Run, D - R),
               (Run, R),
               (0.0, T)]);
      end if;
      return
        Geometry.Polygon
          ([(0.0, 0.0),
            (B, 0.0),
            (B, T),
            (W, R),
            (W, D - R),
            (B, D - T),
            (B, D),
            (0.0, D)]);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Tapered;

   function Hollow_Rectangle_Rounded
     (Width, Height, Thickness, Outer_Radius : Real) return Section_Result
   is
      B                 : constant Real := Width;
      H                 : constant Real := Height;
      T                 : constant Real := Thickness;
      Ro                : constant Real := Outer_Radius;
      Ri                : Real;
      A, S1, S2, Dx, Dy : Real;
      L                 : Local;
      function Wall (V, Dim : Real) return Boolean
      is (V + V < Dim);
      function Moment (Dim, D, Other : Real) return Real is
         Wall_A : constant Real := 4.0 * Other * T;
         Offset : constant Real := (Dim - T) / 2.0;
      begin
         return
           Wall_A
           * (Offset * Offset + T * T / 12.0)
           + 4.0 / 3.0 * T * D * D * D
           + 4.0 * (A * D * D + 2.0 * D * S1 + S2);
      end Moment;
   begin
      if not Valid (B) then
         return Invalid ("width");
      elsif not Valid (H) then
         return Invalid ("height");
      elsif not Valid (T) or else not Wall (T, B) or else not Wall (T, H) then
         return Invalid ("thickness");
      elsif not Valid (Ro)
        or else T >= Ro
        or else not Wall (Ro, B)
        or else not Wall (Ro, H)
      then
         return Invalid ("outer_radius");
      end if;
      Ri := Ro - T;
      A := Pi * T * (Ro + Ri) / 4.0;
      S1 := T * (Ro * Ro + Ro * Ri + Ri * Ri) / 3.0;
      S2 := Pi * T * (Ro + Ri) * (Ro * Ro + Ri * Ri) / 16.0;
      Dx := B / 2.0 - Ro;
      Dy := H / 2.0 - Ro;
      L.Area := 4.0 * T * (Dx + Dy) + 4.0 * A;
      L.Cx := B / 2.0;
      L.Cy := H / 2.0;
      L.Ixx := Moment (H, Dy, Dx);
      L.Iyy := Moment (B, Dx, Dy);
      L.X_Max := B;
      L.Y_Max := H;
      return Finish (L);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Hollow_Rectangle_Rounded;

   function IShape_Symmetric_Filleted
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Root_Radius : Real)
      return Section_Result
   is
      D  : constant Real := Depth;
      B  : constant Real := Flange_Width;
      T  : constant Real := Flange_Thickness;
      W  : constant Real := Web_Thickness;
      R  : constant Real := Root_Radius;
      E  : constant Section_Result := Dimensions (D, B, T, W);
      Hw : constant Real := D - 2.0 * T;
      Yf : constant Real := (D - T) / 2.0;
      A  : constant Real := (1.0 - Pi / 4.0) * R * R;
      S1 : constant Real := R * R * R / 6.0;
      S2 : constant Real := (1.0 / 3.0 - Pi / 16.0) * R * R * R * R;
      Dy : constant Real := D / 2.0 - T - R;
      Dx : constant Real := W / 2.0 + R;
      L  : Local;
   begin
      if not E.Ok then
         return E;
      elsif not Is_Finite (R)
        or else R <= 0.0
        or else not (R + R < Hw)
        or else not (R + R < B - W)
      then
         return Invalid ("root_radius");
      end if;
      L.Area := 2.0 * B * T + W * Hw + 4.0 * A;
      L.Cx := B / 2.0;
      L.Cy := D / 2.0;
      L.Ixx :=
        2.0
        * B
        * T
        * (T * T / 12.0 + Yf * Yf)
        + W * Hw * Hw * Hw / 12.0
        + 4.0 * (A * Dy * Dy + 2.0 * Dy * S1 + S2);
      L.Iyy :=
        2.0
        * T
        * B
        * B
        * B
        / 12.0
        + Hw * W * W * W / 12.0
        + 4.0 * (A * Dx * Dx - 2.0 * Dx * S1 + S2);
      L.X_Max := B;
      L.Y_Max := D;
      return Finish (L);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end IShape_Symmetric_Filleted;

   function IShape_Symmetric_Tapered
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Slope : Real)
      return Section_Result is
   begin
      return
        Tapered
          (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Slope, True);
   end IShape_Symmetric_Tapered;

   function Channel_Tapered
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Slope : Real)
      return Section_Result is
   begin
      return
        Tapered
          (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Slope, False);
   end Channel_Tapered;
end Ricemath_Sections.Formed;
