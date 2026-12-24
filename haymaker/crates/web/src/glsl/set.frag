in vec3 vW, vN, vQ, vM;
flat in ivec3 vT;
flat in vec2 vR;
uniform float uWet, uCheap, uPart;
uniform vec4 uLamp[4];    // brightness of sixteen lamp groups
uniform vec3 uCut;        // see-through hole: x, y, radius
layout(location=0) out vec4 oC;
const int PANE = 4, NEON = 20, LAMP = 21, NEON2 = 27, GLASS = 31, METAL = 10, IRON = 11, STEEL = 16, RUST = 12;
void main() {
  if (uCut.z > 0.) {
    float d = length((gl_FragCoord.xy - uCut.xy) * vec2(1., .55)) / uCut.z;
    // A regular screen, not noise, so the edge of the hole stays calm.
    ivec2 g = ivec2(gl_FragCoord.xy) & 3; int b = (g.x ^ g.y) * 4 + g.y; float th = (float((b * 7) & 15) + .5) / 16.;
    if (smoothstep(.72, 1., d) < th) discard;
  }
  vec3 n = normalize(vN), n0 = n, v = normalize(uEye - vW);
  int m = vT.x; float mat = float(m), row = vR.x;
  float crease = vM.x, open = vM.y, px = length(fwidth(vW));
  vec2 pr = params(row, mat);
  int g = int(vR.y + .5);
  float on = g > 0 ? uLamp[(g - 1) >> 2][(g - 1) & 3] : 1.;
  vec4 pt = uCheap > .5 ? vec4(0.) : pattern(vT.y, float(vT.z), vQ, n, px * .5);
  n = bump(n, vW, pt.x * 1.15);
  // Age: grime under ledges and by the ground, streaks where water runs.
  float wall = 1. - abs(n0.y);
  float dirt = fbm(vec2(vW.x + vW.z * .7, vW.y) * 1.3), run = noise(vec2((vW.x + vW.z) * 9., vW.y * .55)) * noise(vec2((vW.x + vW.z) * 2.3, vW.y * .3 + 4.));
  float grime = (smoothstep(.55, .0, vW.y + dirt * .5) * .75 + smoothstep(.34, .62, run) * .55) * wall + (dirt - .5) * .5;
  float sh = shadowAt(vW, n0);
  float brush = noise(vec2(vW.x + vW.z, vW.y) * 13.) - .5;
  float ndl = dot(n, uKeyDir);
  float k = ndl * .5 + .5; k = min(k, mix(.38, 1., sh));
  float lit = smoothstep(.40, .80, k + brush * .07);
  float edge = clamp(crease * 1.6 - .20, 0., 1.), fold = clamp(-crease * 1.4 - .10, 0., 1.);
  float tone = 1.55 + lit * 1.55 + pt.y - grime * .85 + edge * .75 - fold * 1.1 + brush * .25;
  vec3 alb = ramp(row, mat, tone);
  alb = mix(alb, alb * vec3(.82, .95, 1.06), clamp(grime, 0., 1.) * .35);
  float occ = open * open * .6 + open * .4;
  float hemi = n.y * .5 + .5;
  vec3 c = alb * (mix(uGround, uSky, hemi) * mix(.22, 1., occ) + uKey * lit * mix(.6, 1., open));
  bool metal = m == METAL || m == IRON || m == STEEL || m == GLASS;
  float wet = uWet * smoothstep(.1, .9, n.y + .35) ;
  float shine = max(pr.x, wet * .7);
  vec3 r = reflect(-v, n), hv = vec3(0.);
  for (int i = 0; i < uN; i++) {
    vec3 L = uL[i].xyz - vW; float d = length(L); L /= max(d, .001);
    float a = 1. - d / uL[i].w; if (a <= 0.) continue;
    a *= a;
    float cone = mix(1., smoothstep(.35, .75, L.y), uC[i].w);
    float b = clamp(dot(n, L) * .8 + .28, 0., 1.) * mix(.35, 1., occ);
    c += alb * uC[i].rgb * a * b * cone * 1.6;
    if (uCheap < .5) hv += uC[i].rgb * a * cone * pow(max(0., dot(r, L)), mix(6., 46., shine));
  }
  c += hv * shine * (metal ? ramp(row, mat, 4.5) * 1.5 : vec3(.55)) * mix(.3, 1., open);
  if (metal) c += ramp(row, mat, 4.) * (smoothstep(.0, .7, r.y) * uSky * .55 + smoothstep(.6, .9, dot(r, uKeyDir)) * uKey * sh * .8) * pr.x;
  if (m == GLASS) c += (uSky * .5 + uRim * .3) * smoothstep(.12, .16, fract((vW.x + vW.y * .6) * .55)) * smoothstep(.40, .34, fract((vW.x + vW.y * .6) * .55)) * .35;
  // The street steps back so that the people stand out.
  float back = smoothstep(.25, -.35, vW.z);
  c = mix(c, vec3(lum(c)), .16 * back) * mix(1., .78, back);
  float fr = 1. - max(0., dot(n, v));
  c += uRim * smoothstep(.62, .9, fr) * .16 * open;
  if (pr.y > 0.) {
    vec3 e = ramp(row, mat, 3.6 + .6 * pt.y);
    if (m == NEON || m == NEON2) { e = ramp(row, mat, 3.) * 2.6 + vec3(1.4) * pow(max(0., dot(n, v)), 3.); }
    else if (m == LAMP) e *= 5.;
    else e *= mix(.75, 1.35, noise(vW.xy * 1.7)) * mix(.45, 1., open);
    c = mix(c, e * on, m == PANE ? pr.y : min(1., pr.y * 1.2) * mix(.25, 1., on));
  }
  c += uFlash * alb * vec3(.7, .8, 1.) * (.35 + .5 * hemi) * open;
  oC = vec4(fog(c, vW), 1.);
}
