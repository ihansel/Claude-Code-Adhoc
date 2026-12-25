// Flat things: plates, dots, brushwork, letters, little stages.
in vec2 vU, vP, vUv;
flat in vec4 vT, vB, vK;
flat in vec2 vS;
uniform sampler2D uFont, uCards;
uniform float uT;
uniform vec4 uRay, uCone;
uniform vec3 uPage[5];
layout(location=0) out vec4 oC;
vec3 film(vec3 x) {
  float l = max(x.r, max(x.g, x.b));
  float m = l < .7 ? l : .7 + (1. - exp(-(l - .7) / .55)) * .32;
  vec3 c = x * (m / max(l, 1e-4));
  return mix(c, vec3(m), smoothstep(1.2, 7., l) * .75);
}
void main() {
  int k = int(vK.x + .5);
  float p = vK.z, s = vK.w;
  if (k == 1) {
    // Letters: a map of distances, so any size is sharp.
    float d = (texture(uFont, vUv / vec2(textureSize(uFont, 0))).r - .50196) * 2.;
    float w = max(fwidth(d) * .62, .004);
    float a = smoothstep(-w, w, d + p);
    vec4 c = mix(vT, vB, clamp(vU.y * 1.5 - .25, 0., 1.));
    if (p == 0. && vT.r + vT.g + vT.b > 1.2) c.rgb += .16 * smoothstep(.25, .75, d) * (1. - vU.y);
    a *= c.a; if (a < .003) discard;
    oC = vec4(c.rgb * a, a); return;
  }
  vec2 e = min(vU, 1. - vU) * vS + .5;
  float a = clamp(e.x, 0., 1.) * clamp(e.y, 0., 1.);
  vec4 c = mix(vT, vB, clamp(vU.y, 0., 1.));
  if (k == 2) {
    // Halftone, fading from the top edge down.
    mat2 r = mat2(.866, -.5, .5, .866); vec2 g = r * vP / p, f = fract(g) - .5;
    float w = fwidth(g.x) * 1.2, z = clamp(vU.y, 0., 1.);
    c = vec4(vT.rgb, mix(vT.a, vB.a, z)); a *= smoothstep(w, -w, length(f) - .62 * (1. - z));
  } else if (k == 3) {
    // One pass of a loaded brush, left to right.
    float n = noise(vec2(vU.x * 3. + s * 40., vU.y * 13.)), h = noise(vec2(vU.x * 1.4 + s * 9., vU.y * 46.));
    float lo = .04 * noise(vec2(vU.y * 9., s * 77.)) + .05 * h, hi = 1. - .10 * noise(vec2(vU.y * 11., s * 31.)) - .12 * h * h;
    float y = abs(vU.y - .5) * 2. + (n - .5) * .22;
    a *= smoothstep(lo - .01, lo + .015, vU.x) * smoothstep(hi + .01, hi - .02, vU.x) * smoothstep(1., .90, y);
    a *= 1. - smoothstep(.62, .86, h + (vU.x - .75) * 1.1) * .85;
    c = mix(vT, vB, clamp(vU.x, 0., 1.));
  } else if (k == 4) {
    vec4 q = texture(uCards, vUv / vec2(textureSize(uCards, 0)));
    if (q.a < .003) discard;
    vec3 x = film(q.rgb / q.a * vT.rgb); x = pow(x, vec3(1. / 2.2)); x = mix(x, x * x * (3. - 2. * x), .18);
    if (p > 0.) {
      // Ink alone, until the colour brush has been over it.
      float up = 1. - vU.y + (noise(vec2(vU.x * 11., vU.y * 60.)) - .5) * .10 + (noise(vec2(vU.x * 3., vU.y * 4.)) - .5) * .16;
      if (up > (1. - p) * 1.26 - .13) x = mix(vec3(.045, .040, .058), vec3(.945, .905, .805), step(.40, dot(vec2(lum(x), max(x.r, max(x.g, x.b))), vec2(.5))));
    }
    if (s > .5) {
      // Somebody between us and the great lamp: a black shape, the one colour
      // that burns through it, and a thin edge of light.
      float mx = max(x.r, max(x.g, x.b)), sat = (mx - min(x.r, min(x.g, x.b))) / max(mx, .01);
      float hot = smoothstep(.74, .82, sat) * smoothstep(.40, .46, mx), rim = smoothstep(.80, .84, lum(x));
      x = mix(mix(uPage[0], uPage[3], rim), x, hot); a *= ray(vP, uRay, uCone);
    }
    x = mix(x, vB.rgb, vB.a);
    a *= q.a * vT.a; oC = vec4(x * a, a); return;
  } else if (k == 5) {
    vec2 d = smoothstep(vec2(0.), vec2(.5), vU) * smoothstep(vec2(0.), vec2(.5), 1. - vU);
    a = d.x * d.y;
  } else if (k == 6) {
    // Speed: streaks tearing past.
    float y = vU.y * p, i = floor(y), f = fract(y) - .5, h = hash(vec2(i, s * 91.)), v = vU.x * (1.2 + h) - uT * (2.4 + 3. * h) * sign(vB.r - .5) + h * 9.;
    a *= smoothstep(.5, .1, abs(f)) * smoothstep(.62, 1., fract(v) ) * step(.35, h); c = vec4(vT.rgb, vT.a);
  } else if (k == 7) {
    // A bar of light: glossy, with an edge that burns.
    float dry = noise(vec2(vU.x * vS.x * .035, vU.y * 7.)) - .5; c.rgb = vU.y > .66 + dry * .12 ? vB.rgb * .72 : mix(vT.rgb, vB.rgb, .55);
    a *= smoothstep(0., .8, (1. - vU.x) * vS.x - (noise(vec2(vU.y * 9., 3.)) * 9.));
  }
  a *= c.a; if (a < .002) discard;
  oC = vec4(c.rgb * a, a);
}
