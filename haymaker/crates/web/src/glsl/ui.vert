layout(location=0) in vec2 aQ;
layout(location=1) in vec4 aA;   // x, y, w, h on the page
layout(location=2) in vec4 aUV;  // texels in the sheet or the cards
layout(location=3) in vec4 aT;   // top colour, alpha
layout(location=4) in vec4 aB;   // foot colour, alpha
layout(location=5) in vec4 aK;   // finish, slant, parameter, seed
uniform vec2 uRes, uOut;
out vec2 vU, vP, vUv;
flat out vec4 vT, vB, vK;
flat out vec2 vS;
void main() {
  // One pixel of slack all round, so edges can be softened.
  vec2 px = uRes / uOut, pad = aK.x == 1. || aK.x == 4. ? vec2(0.) : px * 1.5;
  vec2 u = (aQ * (aA.zw + pad * 2.) - pad) / aA.zw;
  vec2 p = aA.xy + u * aA.zw;
  p.x += (1. - u.y) * aA.w * aK.y;
  vU = u; vP = p; vUv = aUV.xy + aQ * aUV.zw;
  vT = aT; vB = aB; vK = aK; vS = aA.zw / px;
  if (aK.x == 4. && aK.y != 0.) vUv.x = aUV.x + (p.x - aA.x) / (aA.z + aA.w * aK.y) * aUV.z;
  gl_Position = vec4(p / uRes * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
}
