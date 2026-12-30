in vec3 vW, vN, vQ, vM;
flat in ivec3 vT;
flat in vec2 vR;
uniform float uWet, uCheap, uPart;
uniform vec4 uLamp[4];    // brightness of sixteen lamp groups
uniform vec3 uCut;        // see-through hole: x, y, radius
uniform vec3 uBars;       // the corner the bars are in: its right edge, its foot, how much of a fight there is
layout(location=0) out vec4 oC;
const int PANE = 4, NEON = 20, LAMP = 21, NEON2 = 27, GLASS = 31, METAL = 10, IRON = 11, STEEL = 16, RUST = 12;
void main() {
  if (uCut.z > 0.) {
    // A torn hole, not a screen of dots.
    vec2 c = (gl_FragCoord.xy - uCut.xy) * vec2(1., .55) / uCut.z;
    if (length(c) < .92 + (noise(vec2(gl_FragCoord.x * .02, gl_FragCoord.y * .22)) - .5) * .30) discard;
  }
  vec3 n = normalize(vN), n0 = n, v = normalize(uEye - vW);
  int m = vT.x; float mat = float(m), row = vR.x;
  float crease = vM.x, open = vM.y, px = length(fwidth(vW));
  vec2 pr = params(row, mat);
  int g = int(vR.y + .5);
  float on = g > 0 ? uLamp[(g - 1) >> 2][(g - 1) & 3] : 1.;
  vec4 pt = uCheap > .5 ? vec4(0.) : pattern(vT.y, float(vT.z), vQ, n, px * .5);
  n = bump(n, vW, pt.x * 1.15);
#ifdef PLAIN
  if (uCut.z > 0.) { oC = vec4(ramp(row, mat, 1.5) * uGround, 0.); return; }
  {
    // Its own colours, the light that falls on it, and what glows.
    float k = max(dot(n, uKeyDir), 0.) * shadowAt(vW, n0), up = n.y * .5 + .5;
    vec3 c = ramp(row, mat, 3. + pt.y * .55), light = mix(uGround, uSky, up) * mix(.35, 1., open) * (1. + min(crease, 0.)) + uKey * k;
    for (int i = 0; i < uN; i++) {
      vec3 l = uLamps[i * 2].xyz - vW; float d = length(l); l /= max(d, .001);
      float a = 1. - d / uLamps[i * 2].w; if (a <= 0.) continue;
      light += uLamps[i * 2 + 1].rgb * a * a * mix(1., smoothstep(.35, .75, l.y), uLamps[i * 2 + 1].w) * clamp(dot(n, l) + .35, 0., 1.);
    }
    c = c * light + ramp(row, mat, 4.5) * pr.y * on * 2.;
    oC = vec4(fog(c, vW) + uFlash * vec3(.35) * k, 0.);
    return;
  }
#endif
  // ---- ink and wash: from here a wall is a value, not a surface ----
  float keep = 1. - uCheap;
  if (uCut.z > 0.) { oC = vec4(value(0., 0.), 0.); return; }   // whatever stands before the fight is solid ink
  vec2 w = vec2(vW.x + vW.z * .7, vW.y);
  float dry = (noise(w * vec2(3.1, 44.)) * .6 + noise(w * vec2(9., 110.)) * .4 - .5) * keep;   // a dry brush, dragged sideways
  float big = fbm(w * .9 + 3.) - .5;
  float loc = pow(lum(ramp(row, mat, 3.)), .4545);         // how light the thing itself is
  // Light: two states only. The edge is torn by the brush, never blurred.
  float K = dot(n0, uKeyDir) - .20 + dry * .22, ak = clamp(fwidth(K), .01, .12);
  float sh = smoothstep(.38, .62, shadowFlat(vW + vec3(dry * .12, dry * .05, 0.), n0));
  float lit = min(smoothstep(-ak, ak, K), sh);
  float shut = smoothstep(.30, .24, open + dry * .12);
  lit *= 1. - shut;
  // Lamps are shapes cut into the black, and turn the wash warm.
  float lamp = 0.;
  for (int i = 0; i < uN; i++) {
    vec3 l = uLamps[i * 2].xyz - vW; float d = length(l); l /= max(d, .001);
    float a = 1. - d / uLamps[i * 2].w; if (a <= 0.) continue;
    lamp += lum(uLamps[i * 2 + 1].rgb) * a * a * mix(1., smoothstep(.35, .75, l.y), uLamps[i * 2 + 1].w) * clamp(dot(n0, l) + .35, 0., 1.);
  }
  float bite = smoothstep(.24, .27, lamp + dry * .16 + big * .10);
  // Three local values. Shadow drops everything to black but the palest things.
  float v0 = 1. + step(.27, loc) + step(.62, loc);
  float hi = tv(v0), lo = tv(v0 - (v0 > 2.5 ? 2. : 3.));
  float t = mix(lo, hi, lit);
  t = mix(t, max(t, tv(v0 - 1. * (1. - lit))), bite);
  // The top of the page falls into solid black: a bed for the letters.
  float drop = smoothstep(-.02, .02, vW.y - 2.04 - big * .60 - dry * .30) * keep * step(-1.2, vW.z);
  t = mix(t, v0 > 2.5 ? T[1] : 0., drop);
  // Joints and seams: drawn in patches only, a darker line in the wash, a lighter one in the black.
  float patchy = smoothstep(.0, .05, abs(big) - .055 + dry * .05);
  float joint = smoothstep(.55, .85, -pt.y) * patchy * keep;
  t = mix(t, t > .2 ? max(0., t - .19) : T[1] * step(.10, lamp), joint * .9);
  float fold = smoothstep(.30, .42, -crease * 1.4 - .10), edge = smoothstep(.45, .60, crease * 1.6 - .20);
  t = mix(t, 0., fold);
  t = max(t, edge * T[1] * step(t, .1) * (1. - drop));
  // Air: far things are held in colour, never in black.
  float air = (1. - exp(-max(0., (uFog.x - vW.z) / uFog.y))) * uFog.z;
  t = mix(t, .33, clamp(step(.18, air) * .45 + step(.45, air) * .25, 0., 1.));
  oC = vec4(value(t, bite), 0.);
  // What is painted red is printed in the spot colour, light or no light.
  if (m == 17 && t < 2.) oC = vec4(uSpot * mix(.20, 1., max(lit, bite)) * (1. - drop * .9), 1.);
  if (pr.y > 0.) {
    float core = smoothstep(.90, .95, dot(n, v));
    bool warmSpot = uSpot.g > .10 && uSpot.b < .10;                    // a stage whose spot is fire or lamplight
    if (warmSpot && (m == LAMP || m == PANE) && on > .3) oC = vec4(uSpot, 1.);
    else if (m == NEON || m == NEON2) oC = on > .3 && (uBars.z < .5 || gl_FragCoord.x > uBars.x || gl_FragCoord.y < uBars.y) ? vec4(mix(uSpot, vec3(.80, .76, .66), core * .80), 1.) : vec4(value(T[1], 0.), 0.);
    else oC = vec4(value(on > .3 ? (m == PANE ? .74 : .95) : T[1], 1.), 0.);
  }
  // Behind the lane, up to the height of a head, a wall keeps its voice down:
  // see the quiet in grade.frag. True black belongs to people.
  if (oC.a < .5) oC.a = .04 * keep * step(vW.z, .58) * smoothstep(2.05, 1.85, vW.y + big * .3 + dry * .2);
  oC.rgb += uFlash * vec3(.35) * lit;
}
