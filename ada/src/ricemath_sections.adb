package body Ricemath_Sections
  with SPARK_Mode => On
is
   function Text (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Input    =>
            return "invalid input " & Item.Name & ": " & Item.Reason;

         when Too_Few_Vertices =>
            declare
               Count : constant String := Vertex_Count'Image (Item.Count);
            begin
               return
                 "a polygon needs at least 3 vertices, got "
                 & Count (Count'First + 1 .. Count'Last);
            end;

         when Zero_Area        =>
            return "the area is 0";

         when Out_Of_Range     =>
            return
              "result "
              & Item.Field
              & " is out of the range of the float type";

         when Success          =>
            return "";
      end case;
   end Text;
end Ricemath_Sections;
