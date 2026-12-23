/* Independent C calls for header exports without oracle rows. */
#include "ricemath_sections.h"
#include <stdio.h>
#include <string.h>

int main(void) {
    const size_t triangles[] = {0,1,4, 0,4,3, 1,2,5, 1,5,4, 3,4,7, 3,7,6, 4,5,8, 4,8,7};
    {
        const double nodes[] = {0,0, 1,0, 2,0, 0,0.5, 1,0.5, 2,0.5, 0,1, 1,1, 2,1};
        {
            rm_sections_section out;
            int32_t code = rm_sections_hollow_rectangle_rounded(5, 8, 0.3, 0.6, &out, NULL);
            if (code != 0) return 1;
            double values[24];
            memcpy(values, &out, sizeof values);
            printf("hollow_rectangle_rounded");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section out;
            int32_t code = rm_sections_i_shape_symmetric_filleted(10, 6, 0.8, 0.4, 0.2, &out, NULL);
            if (code != 0) return 1;
            double values[24];
            memcpy(values, &out, sizeof values);
            printf("i_shape_symmetric_filleted");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section out;
            int32_t code = rm_sections_channel_filleted(10, 4, 1, 1, 0.25, &out, NULL);
            if (code != 0) return 1;
            double values[24];
            memcpy(values, &out, sizeof values);
            printf("channel_filleted");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section out;
            int32_t code = rm_sections_tee_filleted(10, 4, 1, 2, 0.25, &out, NULL);
            if (code != 0) return 1;
            double values[24];
            memcpy(values, &out, sizeof values);
            printf("tee_filleted");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section out;
            int32_t code = rm_sections_angle_filleted(4, 3, 1, 0.25, &out, NULL);
            if (code != 0) return 1;
            double values[24];
            memcpy(values, &out, sizeof values);
            printf("angle_filleted");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section out;
            int32_t code = rm_sections_i_shape_symmetric_tapered(10, 6, 1, 0.5, 0.1, &out, NULL);
            if (code != 0) return 1;
            double values[24];
            memcpy(values, &out, sizeof values);
            printf("i_shape_symmetric_tapered");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section out;
            int32_t code = rm_sections_channel_tapered(10, 4, 1, 1, 0.1, &out, NULL);
            if (code != 0) return 1;
            double values[24];
            memcpy(values, &out, sizeof values);
            printf("channel_tapered");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_moments out;
            int32_t code = rm_sections_shift(4, 2, 0.3, 5, 2, 3, &out, NULL);
            if (code != 0) return 1;
            double values[3];
            memcpy(values, &out, sizeof values);
            printf("shift");
            for (size_t i = 0; i < 3; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_moments out;
            int32_t code = rm_sections_rotate(4, 2, 0.3, 0.7, &out, NULL);
            if (code != 0) return 1;
            double values[3];
            memcpy(values, &out, sizeof values);
            printf("rotate");
            for (size_t i = 0; i < 3; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            struct rm_sections_principal out;
            int32_t code = rm_sections_principal(4, 2, 0.3, &out, NULL);
            if (code != 0) return 1;
            double values[3];
            memcpy(values, &out, sizeof values);
            printf("principal");
            for (size_t i = 0; i < 3; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            double out;
            int32_t code = rm_sections_fem_torsion_constant(nodes, 9, triangles, 8, &out, NULL);
            if (code != 0) return 1;
            double values[1];
            memcpy(values, &out, sizeof values);
            printf("fem_torsion_constant");
            for (size_t i = 0; i < 1; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            double out;
            int32_t code = rm_sections_fem_warping_constant(nodes, 9, triangles, 8, &out, NULL);
            if (code != 0) return 1;
            double values[1];
            memcpy(values, &out, sizeof values);
            printf("fem_warping_constant");
            for (size_t i = 0; i < 1; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            double out[2];
            int32_t code = rm_sections_fem_shear_centre(nodes, 9, triangles, 8, out, NULL);
            if (code != 0) return 1;
            double values[2];
            memcpy(values, &out, sizeof values);
            printf("fem_shear_centre");
            for (size_t i = 0; i < 2; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_shear_areas out;
            int32_t code = rm_sections_fem_shear_areas_pilkey(nodes, 9, triangles, 8, 0.3, &out, NULL);
            if (code != 0) return 1;
            double values[4];
            memcpy(values, &out, sizeof values);
            printf("fem_shear_areas_pilkey");
            for (size_t i = 0; i < 4; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_shear_areas out;
            int32_t code = rm_sections_fem_shear_areas_cowper(nodes, 9, triangles, 8, 0.3, &out, NULL);
            if (code != 0) return 1;
            double values[4];
            memcpy(values, &out, sizeof values);
            printf("fem_shear_areas_cowper");
            for (size_t i = 0; i < 4; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
    }
    {
        const float nodes[] = {0,0, 1,0, 2,0, 0,0.5, 1,0.5, 2,0.5, 0,1, 1,1, 2,1};
        {
            rm_sections_section_f32 out;
            int32_t code = rm_sections_hollow_rectangle_rounded_f32(5, 8, 0.3f, 0.6f, &out, NULL);
            if (code != 0) return 1;
            float values[24];
            memcpy(values, &out, sizeof values);
            printf("hollow_rectangle_rounded_f32");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section_f32 out;
            int32_t code = rm_sections_i_shape_symmetric_filleted_f32(10, 6, 0.8f, 0.4f, 0.2f, &out, NULL);
            if (code != 0) return 1;
            float values[24];
            memcpy(values, &out, sizeof values);
            printf("i_shape_symmetric_filleted_f32");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section_f32 out;
            int32_t code = rm_sections_channel_filleted_f32(10, 4, 1, 1, 0.25f, &out, NULL);
            if (code != 0) return 1;
            float values[24];
            memcpy(values, &out, sizeof values);
            printf("channel_filleted_f32");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section_f32 out;
            int32_t code = rm_sections_tee_filleted_f32(10, 4, 1, 2, 0.25f, &out, NULL);
            if (code != 0) return 1;
            float values[24];
            memcpy(values, &out, sizeof values);
            printf("tee_filleted_f32");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section_f32 out;
            int32_t code = rm_sections_angle_filleted_f32(4, 3, 1, 0.25f, &out, NULL);
            if (code != 0) return 1;
            float values[24];
            memcpy(values, &out, sizeof values);
            printf("angle_filleted_f32");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section_f32 out;
            int32_t code = rm_sections_i_shape_symmetric_tapered_f32(10, 6, 1, 0.5f, 0.1f, &out, NULL);
            if (code != 0) return 1;
            float values[24];
            memcpy(values, &out, sizeof values);
            printf("i_shape_symmetric_tapered_f32");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_section_f32 out;
            int32_t code = rm_sections_channel_tapered_f32(10, 4, 1, 1, 0.1f, &out, NULL);
            if (code != 0) return 1;
            float values[24];
            memcpy(values, &out, sizeof values);
            printf("channel_tapered_f32");
            for (size_t i = 0; i < 24; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_moments_f32 out;
            int32_t code = rm_sections_shift_f32(4, 2, 0.3f, 5, 2, 3, &out, NULL);
            if (code != 0) return 1;
            float values[3];
            memcpy(values, &out, sizeof values);
            printf("shift_f32");
            for (size_t i = 0; i < 3; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_moments_f32 out;
            int32_t code = rm_sections_rotate_f32(4, 2, 0.3f, 0.7f, &out, NULL);
            if (code != 0) return 1;
            float values[3];
            memcpy(values, &out, sizeof values);
            printf("rotate_f32");
            for (size_t i = 0; i < 3; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            struct rm_sections_principal_f32 out;
            int32_t code = rm_sections_principal_f32(4, 2, 0.3f, &out, NULL);
            if (code != 0) return 1;
            float values[3];
            memcpy(values, &out, sizeof values);
            printf("principal_f32");
            for (size_t i = 0; i < 3; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            float out;
            int32_t code = rm_sections_fem_torsion_constant_f32(nodes, 9, triangles, 8, &out, NULL);
            if (code != 0) return 1;
            float values[1];
            memcpy(values, &out, sizeof values);
            printf("fem_torsion_constant_f32");
            for (size_t i = 0; i < 1; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            float out;
            int32_t code = rm_sections_fem_warping_constant_f32(nodes, 9, triangles, 8, &out, NULL);
            if (code != 0) return 1;
            float values[1];
            memcpy(values, &out, sizeof values);
            printf("fem_warping_constant_f32");
            for (size_t i = 0; i < 1; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            float out[2];
            int32_t code = rm_sections_fem_shear_centre_f32(nodes, 9, triangles, 8, out, NULL);
            if (code != 0) return 1;
            float values[2];
            memcpy(values, &out, sizeof values);
            printf("fem_shear_centre_f32");
            for (size_t i = 0; i < 2; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_shear_areas_f32 out;
            int32_t code = rm_sections_fem_shear_areas_pilkey_f32(nodes, 9, triangles, 8, 0.3f, &out, NULL);
            if (code != 0) return 1;
            float values[4];
            memcpy(values, &out, sizeof values);
            printf("fem_shear_areas_pilkey_f32");
            for (size_t i = 0; i < 4; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
        {
            rm_sections_shear_areas_f32 out;
            int32_t code = rm_sections_fem_shear_areas_cowper_f32(nodes, 9, triangles, 8, 0.3f, &out, NULL);
            if (code != 0) return 1;
            float values[4];
            memcpy(values, &out, sizeof values);
            printf("fem_shear_areas_cowper_f32");
            for (size_t i = 0; i < 4; i++) printf(" %a", (double) values[i]);
            putchar('\n');
        }
    }
    return 0;
}
