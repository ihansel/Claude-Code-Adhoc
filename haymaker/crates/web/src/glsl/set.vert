// Scenery: stands still, bar a little wind.
layout(location=0) in vec3 aP;
layout(location=1) in vec4 aN;
layout(location=2) in vec4 aM;
layout(location=3) in vec4 aB;   // palette row, sway, lamp group, spare
layout(location=5) in vec4 aQ;
uniform mat4 uVP;
uniform vec4 uP[3];      // one piece: `render::piece` fills it in
#define uAt uP[0]
#define uHang uP[1]      // stays upright while the deck leans: cosine, sine, about x, y
#define uSpin uP[2].xy
#define uInk uP[2].z
uniform float uFlip, uT, uWind;
out vec3 vW, vN, vQ;
out vec3 vM;
flat out ivec3 vT;
flat out vec2 vR;
void main() {
  mat2 r = mat2(uSpin.x, -uSpin.y, uSpin.y, uSpin.x);
  vec3 p = aP, n = normalize(aN.xyz);
  p.xz = r * p.xz; n.xz = r * n.xz;
  p = p * uAt.w + uAt.xyz;
  float s = aB.y / 255.;
  if (s > 0.) {
    float a = uT * (1.7 + uWind) + p.x * 1.9 + p.z * 1.3;
    p.x += (sin(a) + .5 * sin(a * 2.3 + 1.)) * s * .055 * (.5 + uWind);
    p.z += sin(a * .8 + 2.) * s * .035;
  }
  p.xy = mat2(uHang.x, uHang.y, -uHang.y, uHang.x) * (p.xy - uHang.zw) + uHang.zw;
  n.xy = mat2(uHang.x, uHang.y, -uHang.y, uHang.x) * n.xy;
  p += n * uInk * aQ.w * 4.;
  vW = p; vN = n; vQ = aQ.xyz * 2.;
  vM = vec3(aN.w, aM.y / 255., 0.);
  vT = ivec3(aM.x + .5, aM.z + .5, aM.w + .5);
  vR = aB.xz;
  vec3 w = p; w.y *= uFlip;
  gl_Position = uVP * vec4(w, 1.);
}
