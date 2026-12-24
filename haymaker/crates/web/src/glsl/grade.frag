// The last look: bloom, focus, colour, lens.
in vec2 vU;
uniform sampler2D uScene, uBloom, uDepth;
uniform vec2 uPx;
uniform float uSat, uCon, uWhite, uDanger, uKick, uGrey, uT, uExposure, uFadeAmt, uFocus;
uniform vec3 uTint, uFade, uShadowTint;
uniform vec4 uLens;     // punch centre, strength, spare
layout(location=0) out vec4 oC;
vec3 film(vec3 x) {
  // A gentle shoulder that keeps hue in bright lamps.
  x = max(vec3(0.), x);
  float l = max(x.r, max(x.g, x.b));
  float m = l < .7 ? l : .7 + (1. - exp(-(l - .7) / .55)) * .32;
  vec3 c = x * (m / max(l, 1e-4));
  return mix(c, vec3(m), smoothstep(1.2, 7., l) * .75);
}
void main() {
  vec2 u = vU, d = u - .5;
  if (uLens.z != 0.) { vec2 q = u - uLens.xy; u -= q * uLens.z * exp(-dot(q, q) * 9.); }
  vec3 c;
  if (uKick > .001) {
    vec2 o = d * uKick * .012;
    c = vec3(texture(uScene, u + o).r, texture(uScene, u).g, texture(uScene, u - o).b);
  } else c = texture(uScene, u).rgb;
  c += texture(uBloom, u).rgb;
  c *= uExposure;
  float l = lum(c);
  c = mix(vec3(l), c, uSat * (1. - uGrey));
  c *= uTint;
  c = film(c);
  c = pow(c, vec3(1. / 2.2));
  l = lum(c);
  c = mix(c, c * c * (3. - 2. * c), uCon);
  c += uShadowTint * (1. - smoothstep(0., .5, l)) * .06;
  float v = dot(d * vec2(1.1, 1.), d * vec2(1.1, 1.));
  c *= 1. - smoothstep(.18, .75, v) * .55;
  if (uDanger > 0.) { float e = smoothstep(.10, .50, v); c = mix(c, vec3(.75, .05, .08) * (.4 + l), e * uDanger); }
  c += uWhite;
  c += (hash(gl_FragCoord.xy + fract(uT) * 61.) - .5) * .018;
  c = mix(c, uFade, uFadeAmt);
  oC = vec4(c, 1.);
}
