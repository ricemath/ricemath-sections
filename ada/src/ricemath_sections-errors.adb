package body Ricemath_Sections.Errors
  with SPARK_Mode => Off  --  String concatenation: no length proof.
is
   function To_Text (S : String) return Text is
      R : Text;
   begin
      R.Data (1 .. S'Length) := S;
      R.Last := S'Length;
      return R;
   end To_Text;

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Last);
   end Image;

   function Count_Image (N : Natural) return String is
      Buf : String (1 .. 11) := [others => ' '];
      Pos : Positive := 11;
      V   : Natural := N;
   begin
      loop
         Buf (Pos) := Character'Val (Character'Pos ('0') + V mod 10);
         V := V / 10;
         exit when V = 0;
         Pos := Pos - 1;
      end loop;
      return Buf (Pos .. 11);
   end Count_Image;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input    =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when Too_Few_Vertices =>
            return
              "a polygon needs at least 3 vertices, got "
              & Count_Image (E.Count);

         when Zero_Area        =>
            return "the area is 0";

         when Out_Of_Range     =>
            return
              "result "
              & Image (E.Field)
              & " is out of the range of the float type";
      end case;
   end Message;
end Ricemath_Sections.Errors;
