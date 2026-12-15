with Ada.Characters.Handling;

package body Ricemath_Sections.Plastic is
   use Errors;
   use Geometry;
   use Geometry.Math;
   type Integrals is record
      Area, Moment : Real := 0.0;
   end record;
   function At_Point
     (V : Points; I : Natural; Clockwise, Swap, Mirror : Boolean) return Point
   is
      J : Natural := I;
      P : Point;
      O : constant Point := V (V'First);
   begin
      if Mirror xor Swap xor Clockwise then
         J := V'Length - 1 - J;
      end if;
      P := V (V'First + J);
      P := (P.X - O.X, P.Y - O.Y);
      P := (if Swap then (P.Y, P.X) else P);
      return (P.X, (if Mirror then -P.Y else P.Y));
   end At_Point;
   function Below
     (V               : Points;
      C               : Real;
      Clockwise, Swap : Boolean;
      Mirror          : Boolean := False) return Integrals
   is
      R          : Integrals;
      A, B       : Point;
      Dy, Ua, Ub : Real;
   begin
      for I in 0 .. V'Length - 1 loop
         A := At_Point (V, I, Clockwise, Swap, Mirror);
         B := At_Point (V, (I + 1) mod V'Length, Clockwise, Swap, Mirror);
         if not ((A.Y > C and B.Y > C) or A.Y = B.Y) then
            if A.Y > C then
               A.X := B.X + (A.X - B.X) * ((C - B.Y) / (A.Y - B.Y));
               A.Y := C;
            elsif B.Y > C then
               B.X := A.X + (B.X - A.X) * ((C - A.Y) / (B.Y - A.Y));
               B.Y := C;
            end if;
            Dy := B.Y - A.Y;
            Ua := C - A.Y;
            Ub := C - B.Y;
            R.Area := R.Area + (A.X + B.X) * Dy / 2.0;
            R.Moment :=
              R.Moment
              + Dy
                * (2.0 * A.X * Ua + A.X * Ub + B.X * Ua + 2.0 * B.X * Ub)
                / 6.0;
         end if;
      end loop;
      return R;
   end Below;
   function Equal_Area_Line
     (V : Points; Half_Area : Real; Clockwise, Swap : Boolean) return Point
   is
      Lo, Hi : Real := At_Point (V, 0, Clockwise, Swap, False).Y;
      P      : Point;
      Mid    : Real;
   begin
      for I in 0 .. V'Length - 1 loop
         P := At_Point (V, I, Clockwise, Swap, False);
         Lo := Real'Min (Lo, P.Y);
         Hi := Real'Max (Hi, P.Y);
      end loop;
      loop
         Mid := (Lo + Hi) / 2.0;
         exit when not (Lo < Mid and Mid < Hi);
         if Below (V, Mid, Clockwise, Swap).Area < Half_Area then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return
        (Hi,
         Below (V, Hi, Clockwise, Swap).Moment
         + Below (V, -Hi, Clockwise, Swap, True).Moment);
   end Equal_Area_Line;
   function Polygon_Plastic (Vertices : Points) return Plastic_Result is
      N            : constant Natural := Vertices'Length;
      A, B         : Point;
      Origin, X, Y : Point;
      A2           : Real := 0.0;
      R            : Geometry.Values.Plastic;
      J            : Natural;
   begin
      if N < 3 then
         return (Ok => False, Fault => (Too_Few_Vertices, N));
      end if;
      for P of Vertices loop
         if not Is_Finite (P.X) or else not Is_Finite (P.Y) then
            return
              (False,
               (Invalid_Input,
                To_Text ("vertices"),
                To_Text ("must be finite")));
         end if;
      end loop;
      Origin := Vertices (Vertices'First);
      for I in 0 .. N - 1 loop
         J := (I + 1) mod N;
         A := At_Point (Vertices, I, False, False, False);
         B := At_Point (Vertices, J, False, False, False);
         A2 := A2 + (A.X * B.Y - B.X * A.Y);
      end loop;
      if A2 / 2.0 = 0.0 then
         return (Ok => False, Fault => (Kind => Zero_Area));
      end if;
      if not Is_Finite (A2) then
         return (Ok => False, Fault => (Out_Of_Range, To_Text ("zpx")));
      end if;
      Y := Equal_Area_Line (Vertices, abs A2 / 4.0, A2 < 0.0, False);
      X := Equal_Area_Line (Vertices, abs A2 / 4.0, A2 < 0.0, True);
      R := (Y.Y, X.Y, Origin.X + X.X, Origin.Y + Y.X);
      declare
         type Output is (Zpx, Zpy, X_Pna, Y_Pna);
         V : constant array (Output) of Real :=
           [R.Zpx, R.Zpy, R.X_Pna, R.Y_Pna];
      begin
         for F in Output loop
            if not Is_Finite (V (F))
              or else (F <= Zpy and then V (F) < Min_Positive)
            then
               return
                 (False,
                  (Out_Of_Range,
                   To_Text
                     (Ada.Characters.Handling.To_Lower (Output'Image (F)))));
            end if;
         end loop;
      end;
      return (True, (Kind => Zero_Area), R);
   end Polygon_Plastic;
end Ricemath_Sections.Plastic;
