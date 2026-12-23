layout(location=0) in vec2 q;
layout(location=1) in vec4 a0; // centre x, y; half w, h
layout(location=2) in vec4 a1; // rotation, shape, seed, add (0 covers, 1 adds)
layout(location=3) in vec4 a2; // colour, alpha
layout(location=4) in vec4 a3; // shape parameter, life 0..1, glow, unused
uniform vec2 uRes;
out vec2 vU;
flat out vec4 vA0, vA1, vA2, vA3;
void main() {
  vU = q * 2. - 1.;
  vec2 l = vU * a0.zw;
  float s = sin(a1.x), c = cos(a1.x);
  vec2 p = a0.xy + vec2(l.x * c - l.y * s, l.x * s + l.y * c);
  vA0 = a0; vA1 = a1; vA2 = a2; vA3 = a3;
  gl_Position = vec4(p / uRes * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
}
