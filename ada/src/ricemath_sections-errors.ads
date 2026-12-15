--  The error values. An error is a value, not an exception.

package Ricemath_Sections.Errors
  with SPARK_Mode => On, Pure
is
   Max_Text : constant := 80;

   subtype Text_Length is Natural range 0 .. Max_Text;

   --  A short text of at most Max_Text characters.
   type Text is record
      Data : String (1 .. Max_Text) := [others => ' '];
      Last : Text_Length := 0;
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Last;

   type Error_Kind is
     (Invalid_Input, Too_Few_Vertices, Zero_Area, Out_Of_Range);

   --  One record for every variant of the Rust Error enum.
   type Error (Kind : Error_Kind := Zero_Area) is record
      case Kind is
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Too_Few_Vertices =>
            Count : Natural;

         when Zero_Area =>
            null;

         when Out_Of_Range =>
            Field : Text;
      end case;
   end record;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;
end Ricemath_Sections.Errors;
