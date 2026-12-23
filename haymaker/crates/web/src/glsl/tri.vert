layout(location=0) in vec2 a0;
layout(location=1) in vec4 a1; // colour premultiplied, coverage
layout(location=2) in float a2; // glow
uniform vec2 uRes;
out vec4 vC; out float vG;
void main() { vC = a1; vG = a2; gl_Position = vec4(a0 / uRes * vec2(2., -2.) + vec2(-1., 1.), 0., 1.); }
