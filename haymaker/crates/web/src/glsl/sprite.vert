layout(location=0) in vec2 q;
layout(location=1) in vec4 a0; // ground point x, y; scale x, y
layout(location=2) in vec4 a1; // atlas u, v, w, h
layout(location=3) in vec4 a2; // layer, palette row, origin x, y
layout(location=4) in vec4 a3; // depth z, height of the origin, flash, alpha
layout(location=5) in vec4 a4; // added colour, unused
layout(location=6) in vec4 a5; // shear x, shear y, shadow strength, glow
uniform vec2 uRes;
uniform float uCam;
uniform int uMode;
out vec2 vUv;
flat out vec4 vA2;
flat out vec4 vA1;
flat out vec4 vA3;
flat out vec4 vA4;
flat out vec4 vA5;
flat out float vFx;
out vec3 vW;
void main() {
  vUv = q * a1.zw;
  vec2 l = (vUv - a2.zw) * a0.zw;
  vec2 p = a0.xy + l;
  if (uMode == 2) {
    float h = -l.y + a3.y;
    p = a0.xy + vec2(l.x + h * a5.x, h * a5.y + a3.y * 0.);
  }
  vA1 = a1; vA2 = a2; vA3 = a3; vA4 = a4; vA5 = a5;
  vFx = a0.z < 0. ? -1. : 1.;
  vW = vec3(uCam + p.x, a3.y - l.y * (uMode == 1 ? -1. : 1.), a3.x);
  gl_Position = vec4(p / uRes * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
}
