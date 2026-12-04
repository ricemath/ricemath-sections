% EXAMPLE Typical calls of ricemath.sections, with fixed output text.
%
% Run it with the folders matlab/src, matlab/generated and the MEX file on the path.
%
% Copyright (c) 2026 Kevin J. Rice

r = ricemath.sections.rectangle(3, 2);
fprintf('rectangle area %.12g ixx %.12g\n', r.area, r.ixx);

c = ricemath.sections.circle(2);
fprintf('circle area %.12g ixx %.12g\n', c.area, c.ixx);

fprintf('torsion_circle %.12g\n', ricemath.sections.torsion_circle(2));

p = ricemath.sections.principal(4, 2, 1);
fprintf('principal i1 %.12g i2 %.12g theta %.12g\n', p.i1, p.i2, p.theta);

fprintf('version %s\n', ricemath.sections.version());

[bad, err] = ricemath.sections.rectangle(0, 2);
fprintf('error empty %d kind %s code %d field %s\n', isempty(bad), err.kind_name, err.code, ...
        err.field);
fprintf('message %s\n', err.message);
