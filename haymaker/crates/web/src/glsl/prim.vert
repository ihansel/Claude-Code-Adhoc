layout(location=0) in vec2 aQ;
layout(location=1) in vec4 aA;   // place, 1: lies flat, below 0: metres nearer for whoever asks
layout(location=2) in vec4 aB;   // half size, turn, shape
layout(location=3) in vec4 aC;   // colour
layout(location=4) in vec4 aD;   // parameter, life, glow, add + seed/2
uniform mat4 uVP;
uniform vec3 uLens;              // z: 1 on the page, where xy is its size
out vec2 vU;
out float vD;
flat out vec4 vB, vC, vP;
void main() {
  vec2 u = aQ * 2. - 1.;
  float s = sin(aB.z), c = cos(aB.z);
  vec2 o = vec2(u.x * aB.x * c - u.y * aB.y * s, u.x * aB.x * s + u.y * aB.y * c);
  vU = u; vB = aB; vC = aC; vP = aD;
  if (uLens.z > .5) { vec2 p = (aA.xy + vec2(o.x, -o.y)) / uLens.xy; gl_Position = vec4(p.x * 2. - 1., 1. - p.y * 2., 0., 1.); vD = 0.; vU.y = -u.y; return; }
  if (aA.w > .5) { gl_Position = uVP * vec4(aA.xyz + vec3(o.x, .012, o.y), 1.); }
  else { gl_Position = uVP * vec4(aA.xyz, 1.); gl_Position.xy += o * uLens.xy; }
  vD = gl_Position.w + min(aA.w, 0.);
}
