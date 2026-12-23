function [out, err] = angle_filleted(leg_x, leg_y, thickness, root_radius)
% ANGLE_FILLETED Result of the C function rm_sections_angle_filleted.
%
%   out = ricemath.sections.angle_filleted(leg_x, leg_y, thickness, root_radius)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   leg_x  length
%   leg_y  length
%   thickness  length
%   root_radius  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  [out, err] = ricemath_sections_call('angle_filleted', nargout, leg_x, leg_y, thickness, root_radius);
end
