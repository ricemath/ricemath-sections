--  Geometry only. Use one length unit for all inputs.

package Ricemath_Sections
  with SPARK_Mode => On
is
   Version     : constant String := "0.1.1";
   Batch_Chunk : constant := 64;

   --  Count has the range of Rust usize on the target.
   type Vertex_Count is mod 2**Standard'Address_Size;
   type Status_Kind is
     (Success, Invalid_Input, Too_Few_Vertices, Zero_Area, Out_Of_Range);

   --  Core field names and reasons fit in 128 characters.
   subtype Diagnostic_Length is Natural range 0 .. 128;

   --  Strings are stored in the value. No pointer or allocation is needed.
   type Error
     (Kind          : Status_Kind := Success;
      Name_Length   : Diagnostic_Length := 0;
      Reason_Length : Diagnostic_Length := 0)
   is record
      case Kind is
         when Invalid_Input =>
            Name   : String (1 .. Name_Length);
            Reason : String (1 .. Reason_Length);

         when Too_Few_Vertices =>
            Count : Vertex_Count;

         when Out_Of_Range =>
            Field : String (1 .. Name_Length);

         when Success | Zero_Area =>
            null;
      end case;
   end record;

   function Text (Item : Error) return String;

   type Batch_Status_Kind is (Length_Mismatch, Vertex_Layout);
   type Batch_Error
     (Kind            : Batch_Status_Kind := Length_Mismatch;
      Argument_Length : Diagnostic_Length := 0)
   is record
      case Kind is
         when Length_Mismatch =>
            Argument        : String (1 .. Argument_Length);
            Expected, Found : Vertex_Count;

         when Vertex_Layout =>
            Len, Polygons : Vertex_Count;
      end case;
   end record;
end Ricemath_Sections;
