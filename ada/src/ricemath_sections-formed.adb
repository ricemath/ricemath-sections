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
   type Part is record
      X, Y, W, H : Real;
   end record;
   type Parts is array (Positive range <>) of Part;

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

   function Base (Items : Parts; B, D : Real) return Section_Result is
      L       : Local;
      A, X, Y : Real;
   begin
      for P of Items loop
         A := P.W * P.H;
         L.Area := L.Area + A;
         L.Cx := L.Cx + A * (P.X + P.W / 2.0);
         L.Cy := L.Cy + A * (P.Y + P.H / 2.0);
      end loop;
      L.Cx := L.Cx / L.Area;
      L.Cy := L.Cy / L.Area;
      for P of Items loop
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
   function Rectangle (Width, Height : Real) return Section_Result is
   begin
      if not Valid (Width) then
         return Invalid ("width");
      elsif not Valid (Height) then
         return Invalid ("height");
      end if;
      return Base ([(0.0, 0.0, Width, Height)], Width, Height);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Rectangle;

   function Hollow_Rectangle
     (Width, Height, Thickness : Real) return Section_Result is
   begin
      if not Valid (Width) then
         return Invalid ("width");
      elsif not Valid (Height) then
         return Invalid ("height");
      elsif not Valid (Thickness)
        or else Thickness >= Width / 2.0
        or else Thickness >= Height / 2.0
      then
         return Invalid ("thickness");
      end if;
      return
        Base
          ([(0.0, 0.0, Width, Thickness),
            (0.0, Height - Thickness, Width, Thickness),
            (0.0, Thickness, Thickness, Height - 2.0 * Thickness),
            (Width - Thickness,
             Thickness,
             Thickness,
             Height - 2.0 * Thickness)],
           Width,
           Height);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Hollow_Rectangle;

   function IShape
     (Depth,
      Top_Width,
      Top_Thickness,
      Bottom_Width,
      Bottom_Thickness,
      Web_Thickness : Real) return Section_Result
   is
      Wide : constant Real := Real'Max (Top_Width, Bottom_Width);
   begin
      if not Valid (Depth) then
         return Invalid ("depth");
      elsif not Valid (Top_Width) then
         return Invalid ("top_width");
      elsif not Valid (Top_Thickness) then
         return Invalid ("top_thickness");
      elsif not Valid (Bottom_Width) then
         return Invalid ("bottom_width");
      elsif not Valid (Bottom_Thickness) then
         return Invalid ("bottom_thickness");
      elsif Top_Thickness + Bottom_Thickness >= Depth then
         return Invalid ("top_thickness");
      elsif not Valid (Web_Thickness)
        or else Web_Thickness >= Top_Width
        or else Web_Thickness >= Bottom_Width
      then
         return Invalid ("web_thickness");
      end if;
      return
        Base
          ([((Wide - Bottom_Width) / 2.0, 0.0, Bottom_Width, Bottom_Thickness),
            ((Wide - Web_Thickness) / 2.0,
             Bottom_Thickness,
             Web_Thickness,
             Depth - Top_Thickness - Bottom_Thickness),
            ((Wide - Top_Width) / 2.0,
             Depth - Top_Thickness,
             Top_Width,
             Top_Thickness)],
           Wide,
           Depth);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end IShape;

   function IShape_Symmetric
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result
   is
      E : constant Section_Result :=
        Dimensions (Depth, Flange_Width, Flange_Thickness, Web_Thickness);
   begin
      if not E.Ok then
         return E;
      end if;
      return
        Base
          ([(0.0, 0.0, Flange_Width, Flange_Thickness),
            ((Flange_Width - Web_Thickness) / 2.0,
             Flange_Thickness,
             Web_Thickness,
             Depth - 2.0 * Flange_Thickness),
            (0.0, Depth - Flange_Thickness, Flange_Width, Flange_Thickness)],
           Flange_Width,
           Depth);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end IShape_Symmetric;

   function Channel
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result
   is
      E : constant Section_Result :=
        Dimensions (Depth, Flange_Width, Flange_Thickness, Web_Thickness);
   begin
      if not E.Ok then
         return E;
      end if;
      return
        Base
          ([(0.0, 0.0, Flange_Width, Flange_Thickness),
            (0.0,
             Flange_Thickness,
             Web_Thickness,
             Depth - 2.0 * Flange_Thickness),
            (0.0, Depth - Flange_Thickness, Flange_Width, Flange_Thickness)],
           Flange_Width,
           Depth);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Channel;

   function Tee
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result
   is
      E : constant Section_Result :=
        Dimensions
          (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Tee => True);
   begin
      if not E.Ok then
         return E;
      end if;
      return
        Base
          ([(0.0, Depth - Flange_Thickness, Flange_Width, Flange_Thickness),
            ((Flange_Width - Web_Thickness) / 2.0,
             0.0,
             Web_Thickness,
             Depth - Flange_Thickness)],
           Flange_Width,
           Depth);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Tee;

   function Angle (Leg_X, Leg_Y, Thickness : Real) return Section_Result is
   begin
      if not Valid (Leg_X) then
         return Invalid ("leg_x");
      elsif not Valid (Leg_Y) then
         return Invalid ("leg_y");
      elsif not Valid (Thickness)
        or else Thickness >= Leg_X
        or else Thickness >= Leg_Y
      then
         return Invalid ("thickness");
      end if;
      return
        Base
          ([(0.0, 0.0, Leg_X, Thickness),
            (0.0, Thickness, Thickness, Leg_Y - Thickness)],
           Leg_X,
           Leg_Y);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Angle;

   function Z_Shape
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result
   is
      E      : constant Section_Result :=
        Dimensions (Depth, Flange_Width, Flange_Thickness, Web_Thickness);
      Offset : constant Real := Flange_Width - Web_Thickness;
   begin
      if not E.Ok then
         return E;
      end if;
      return
        Base
          ([(0.0, 0.0, Flange_Width, Flange_Thickness),
            (Offset,
             Flange_Thickness,
             Web_Thickness,
             Depth - 2.0 * Flange_Thickness),
            (Offset,
             Depth - Flange_Thickness,
             Flange_Width,
             Flange_Thickness)],
           Offset + Flange_Width,
           Depth);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Z_Shape;

   function Triangle
     (Base_Length, Height, Apex_Offset : Real) return Section_Result is
   begin
      if not Valid (Base_Length) then
         return Invalid ("base");
      elsif not Valid (Height) then
         return Invalid ("height");
      elsif not Is_Finite (Apex_Offset) then
         return Invalid ("apex_offset");
      end if;
      if Apex_Offset < 0.0 then
         --  The origin is the lower left of the box: shift right.
         return
           Geometry.Polygon
             ([(-Apex_Offset, 0.0),
               (Base_Length - Apex_Offset, 0.0),
               (0.0, Height)]);
      end if;
      return
        Geometry.Polygon
          ([(0.0, 0.0), (Base_Length, 0.0), (Apex_Offset, Height)]);
   end Triangle;

   function Trapezoid
     (Bottom_Width, Top_Width, Height : Real) return Section_Result
   is
      Shift : constant Real := (Bottom_Width - Top_Width) / 2.0;
   begin
      if not Valid (Bottom_Width) then
         return Invalid ("bottom_width");
      elsif not Valid (Top_Width) then
         return Invalid ("top_width");
      elsif not Valid (Height) then
         return Invalid ("height");
      end if;
      if Shift >= 0.0 then
         return
           Geometry.Polygon
             ([(0.0, 0.0),
               (Bottom_Width, 0.0),
               (Shift + Top_Width, Height),
               (Shift, Height)]);
      end if;
      return
        Geometry.Polygon
          ([(-Shift, 0.0),
            (-Shift + Bottom_Width, 0.0),
            (Top_Width, Height),
            (0.0, Height)]);
   end Trapezoid;

   function Sym_Local
     (Area, Ixx, Iyy, Half_W, Half_H : Real) return Section_Result
   is
      L : Local;
   begin
      L.Area := Area;
      L.Ixx := Ixx;
      L.Iyy := Iyy;
      L.Cx := Half_W;
      L.Cy := Half_H;
      L.X_Max := Half_W + Half_W;
      L.Y_Max := Half_H + Half_H;
      return Finish (L);
   end Sym_Local;

   function Circle (Diameter : Real) return Section_Result is
      D2 : Real;
   begin
      if not Valid (Diameter) then
         return Invalid ("diameter");
      end if;
      D2 := Diameter * Diameter;
      return
        Sym_Local
          (Pi * D2 / 4.0,
           Pi * D2 * D2 / 64.0,
           Pi * D2 * D2 / 64.0,
           Diameter / 2.0,
           Diameter / 2.0);
   end Circle;

   function Hollow_Circle (Diameter, Thickness : Real) return Section_Result is
      Inner : Real;
      I     : Real;
   begin
      if not Valid (Diameter) then
         return Invalid ("diameter");
      elsif not Valid (Thickness) or else Thickness >= Diameter / 2.0 then
         return Invalid ("thickness");
      end if;
      Inner := Diameter - 2.0 * Thickness;
      --  d**4 - di**4 = 4 t (d - t) (d**2 + di**2): no cancellation.
      I :=
        Pi
        / 64.0
        * 4.0
        * Thickness
        * (Diameter - Thickness)
        * (Diameter * Diameter + Inner * Inner);
      return
        Sym_Local
          (Pi * Thickness * (Diameter - Thickness),
           I,
           I,
           Diameter / 2.0,
           Diameter / 2.0);
   end Hollow_Circle;

   --  x - sin x without cancellation for small x (series as in the Rust code).
   function X_Minus_Sin (X : Real) return Real is
      X2  : Real;
      Acc : Real := 1.0;
   begin
      if X < 1.0 then
         X2 := X * X;
         for N in reverse 2 .. 9 loop
            Acc := 1.0 - X2 / Real (2 * N * (2 * N + 1)) * Acc;
         end loop;
         return X * X2 / 6.0 * Acc;
      end if;
      return X - Sin (X);
   end X_Minus_Sin;

   function Valid_Half_Angle (A : Real) return Boolean
   is (Is_Finite (A) and then A > 0.0 and then A <= Pi);

   function Circular_Sector (Radius, Half_Angle : Real) return Section_Result
   is
      A, R2, R4, Q, Yb, S2, C, Xw, Ymin : Real;
      L                                 : Local;
   begin
      if not Valid (Radius) then
         return Invalid ("radius");
      elsif not Valid_Half_Angle (Half_Angle) then
         return Invalid ("half_angle");
      end if;
      R2 := Radius * Radius;
      R4 := R2 * R2;
      A := Half_Angle * R2;
      Q := 2.0 * R2 * Radius * Sin (Half_Angle) / 3.0;
      Yb := Q / A;
      S2 := Sin (2.0 * Half_Angle);
      Xw :=
        (if Half_Angle >= Pi / 2.0 then Radius else Radius * Sin (Half_Angle));
      C := Radius * Cos (Half_Angle);
      Ymin := (if C < 0.0 then C else 0.0);
      L.Area := A;
      L.Ixx := R4 / 8.0 * (2.0 * Half_Angle + S2) - A * Yb * Yb;
      L.Iyy := R4 / 8.0 * X_Minus_Sin (2.0 * Half_Angle);
      L.Cx := Xw;
      L.Cy := Yb - Ymin;
      L.X_Max := 2.0 * Xw;
      L.Y_Max := Radius - Ymin;
      return Finish (L);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Circular_Sector;

   function Circular_Segment (Radius, Half_Angle : Real) return Section_Result
   is
      Nodes                                   :
        constant array (1 .. 8) of Long_Float :=
          [0.095_012_509_837_637_44,
           0.281_603_550_779_258_9,
           0.458_016_777_657_227_37,
           0.617_876_244_402_643_8,
           0.755_404_408_355_003,
           0.865_631_202_387_831_8,
           0.944_575_023_073_232_6,
           0.989_400_934_991_649_9];
      Weights                                 :
        constant array (1 .. 8) of Long_Float :=
          [0.189_450_610_455_068_5,
           0.182_603_415_044_923_58,
           0.169_156_519_395_002_54,
           0.149_595_988_816_576_74,
           0.124_628_971_255_533_88,
           0.095_158_511_682_492_79,
           0.062_253_523_938_647_894,
           0.027_152_459_411_754_096];
      R2, R4, Area, Cb, Ixx, Iyy, Xw, Sh, Sh2 : Real;
      L                                       : Local;
   begin
      if not Valid (Radius) then
         return Invalid ("radius");
      elsif not Valid_Half_Angle (Half_Angle) then
         return Invalid ("half_angle");
      end if;
      R2 := Radius * Radius;
      R4 := R2 * R2;
      if Half_Angle <= Pi / 2.0 then
         declare
            Sa, Sm, Si, Sj  : Real := 0.0;
            U, Cu, Su, H, F : Real;
         begin
            for K in Nodes'Range loop
               U := Half_Angle * From_F64 (Nodes (K));
               Cu := Cos (U);
               Su := Sin (U);
               H :=
                 2.0
                 * Sin ((Half_Angle + U) * 0.5)
                 * Sin ((Half_Angle - U) * 0.5);
               F := From_F64 (Weights (K)) * Half_Angle * Cu;
               Sa := Sa + 2.0 * F * H;
               Sm := Sm + F * H * H;
               Si := Si + 2.0 * F * H * H * H / 3.0;
               Sj := Sj + 2.0 * F * Su * Su * H;
            end loop;
            Area := R2 * Sa;
            Cb := Radius * (Sm / Sa);
            Ixx := R4 * Si - Area * Cb * Cb;
            Iyy := R4 * Sj;
         end;
      else
         declare
            Sa           : constant Real := Sin (Half_Angle);
            Ca           : constant Real := Cos (Half_Angle);
            S2           : constant Real := Sin (2.0 * Half_Angle);
            Q, Yb, Ixx_O : Real;
         begin
            Area := R2 / 2.0 * (2.0 * Half_Angle - S2);
            Q := 2.0 * R2 * Radius * Sa * Sa * Sa / 3.0;
            Yb := Q / Area;
            Ixx_O :=
              R4
              / 8.0
              * (2.0 * Half_Angle + S2)
              - R4 * Sa * Ca * Ca * Ca / 2.0;
            Iyy :=
              R4
              / 8.0
              * (2.0 * Half_Angle - S2)
              - R4 * Ca * Sa * Sa * Sa / 6.0;
            Cb := Yb - Radius * Ca;
            Ixx := Ixx_O - Area * Yb * Yb;
         end;
      end if;
      Xw :=
        (if Half_Angle >= Pi / 2.0 then Radius else Radius * Sin (Half_Angle));
      Sh := Sin (Half_Angle / 2.0);
      Sh2 := Sh * Sh;
      L.Area := Area;
      L.Ixx := Ixx;
      L.Iyy := Iyy;
      L.Cx := Xw;
      L.Cy := Cb;
      L.X_Max := 2.0 * Xw;
      L.Y_Max := 2.0 * Radius * Sh2;
      return Finish (L);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Circular_Segment;

   function Semicircle (Diameter : Real) return Section_Result is
      R, R4, Yb, Ixx : Real;
      L              : Local;
   begin
      if not Valid (Diameter) then
         return Invalid ("diameter");
      end if;
      R := Diameter / 2.0;
      R4 := R * R * R * R;
      Yb := 4.0 * R / (3.0 * Pi);
      Ixx := (Pi / 8.0 - 8.0 / (9.0 * Pi)) * R4;
      L.Area := Pi * R * R / 2.0;
      L.Ixx := Ixx;
      L.Iyy := Pi * R4 / 8.0;
      L.Cx := R;
      L.Cy := Yb;
      L.X_Max := Diameter;
      L.Y_Max := R;
      return Finish (L);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Semicircle;

   function Ellipse (Width, Height : Real) return Section_Result is
   begin
      if not Valid (Width) then
         return Invalid ("width");
      elsif not Valid (Height) then
         return Invalid ("height");
      end if;
      return
        Sym_Local
          (Pi * Width * Height / 4.0,
           Pi / 64.0 * Width * Height * Height * Height,
           Pi / 64.0 * Width * Width * Width * Height,
           Width / 2.0,
           Height / 2.0);
   end Ellipse;

   function Hollow_Ellipse
     (Width, Height, Inner_Width, Inner_Height : Real) return Section_Result
   is
      Dw, Dh, Cubic_H, Cubic_W : Real;
   begin
      if not Valid (Width) then
         return Invalid ("width");
      elsif not Valid (Height) then
         return Invalid ("height");
      elsif not Valid (Inner_Width) or else Inner_Width >= Width then
         return Invalid ("inner_width");
      elsif not Valid (Inner_Height) or else Inner_Height >= Height then
         return Invalid ("inner_height");
      end if;
      Dw := Width - Inner_Width;
      Dh := Height - Inner_Height;
      --  w h**3 - wi hi**3 = dw h**3 + wi (h - hi) (h**2 + h hi + hi**2): no
      --  cancellation.
      Cubic_H :=
        Dw
        * Height
        * Height
        * Height
        + Inner_Width
          * Dh
          * (Height
             * Height
             + Height * Inner_Height
             + Inner_Height * Inner_Height);
      Cubic_W :=
        Dh
        * Width
        * Width
        * Width
        + Inner_Height
          * Dw
          * (Width * Width + Width * Inner_Width + Inner_Width * Inner_Width);
      return
        Sym_Local
          (Pi / 4.0 * (Dw * Height + Inner_Width * Dh),
           Pi / 64.0 * Cubic_H,
           Pi / 64.0 * Cubic_W,
           Width / 2.0,
           Height / 2.0);
   end Hollow_Ellipse;

   function Regular_Polygon
     (Sides : Positive; Circumradius : Real) return Section_Result
   is
      N                                     : constant Real := Real (Sides);
      Turn                                  : constant Real := 2.0 * Pi / N;
      S2                                    : constant Real := Sin (Turn);
      L                                     : Local;
      Phi, X, Y, X_Min, X_Max, Y_Min, Y_Max : Real;
   begin
      if Sides < 3 then
         return Invalid ("sides");
      elsif not Valid (Circumradius) then
         return Invalid ("circumradius");
      end if;
      --  The vertex k lies at -pi/2 - pi/n + 2 pi k/n: the bottom edge is
      --  flat.
      for K in 0 .. Sides - 1 loop
         exit when K >= 4096;
         Phi := -(Pi / 2.0) - Pi / N + Turn * Real (K);
         X := Circumradius * Cos (Phi);
         Y := Circumradius * Sin (Phi);
         if K = 0 then
            X_Min := X;
            X_Max := X;
            Y_Min := Y;
            Y_Max := Y;
         else
            X_Min := Real'Min (X_Min, X);
            X_Max := Real'Max (X_Max, X);
            Y_Min := Real'Min (Y_Min, Y);
            Y_Max := Real'Max (Y_Max, Y);
         end if;
      end loop;
      if Sides > 4096 then
         --  Closed form of the box: the extreme vertices of a large polygon.
         declare
            Half   : constant Real := Pi / N;
            Apo    : constant Real := Circumradius * Cos (Half);
            Q      : constant Natural := (Sides mod 4 + 2) mod 4;
            Top    : constant Real :=
              (if Sides mod 2 = 1 then Circumradius else Apo);
            X_Half : constant Real :=
              (case Natural'Min (Q, 4 - Q) is
                 when 0      => Circumradius,
                 when 1      => Circumradius * Cos (Half / 2.0),
                 when others => Apo);
         begin
            X_Min := -X_Half;
            X_Max := X_Half;
            Y_Min := -Apo;
            Y_Max := Top;
         end;
      end if;
      L.Area := N * Circumradius * Circumradius * S2 / 2.0;
      L.Ixx :=
        N
        * Circumradius
        * Circumradius
        * Circumradius
        * Circumradius
        * S2
        * (2.0 + Cos (Turn))
        / 24.0;
      L.Iyy := L.Ixx;
      L.Cx := -X_Min;
      L.Cy := -Y_Min;
      L.X_Max := X_Max - X_Min;
      L.Y_Max := Y_Max - Y_Min;
      return Finish (L);
   exception
      when Constraint_Error =>
         return (False, (Out_Of_Range, To_Text ("area")));
   end Regular_Polygon;
end Ricemath_Sections.Formed;
