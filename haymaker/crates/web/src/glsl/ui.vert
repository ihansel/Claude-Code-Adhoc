layout(location=0) in vec2 q;
layout(location=1) in vec4 a0; // x, y, w, h
layout(location=2) in vec4 a1; // u, v, w, h in atlas pixels; w < 0 is a plain fill
layout(location=3) in vec4 a2; // top colour, alpha
layout(location=4) in vec4 a3; // bottom colour, slant
uniform vec2 uRes;
out vec2 vUv; out float vT;
flat out vec4 vA, vB, vR;
void main() {
  vec2 p = a0.xy + q * a0.zw;
  p.x += (1. - q.y) * a0.w * a3.w;
  vUv = a1.xy + q * abs(a1.zw); vT = q.y;
  vA = a2; vB = a3; vR = a1;
  gl_Position = vec4(p / uRes * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
}
