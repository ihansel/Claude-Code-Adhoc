in vec4 vC; in float vG;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oGlow;
void main() {
  float m = max(vC.r, max(vC.g, vC.b));
  float q = m > .001 ? floor(m * 5. + bayer(gl_FragCoord.xy)) / 5. / m : 0.;
  oCol = vec4(vC.rgb * q, vC.a); oGlow = vec4(vC.rgb * q * vG, 0.);
}
