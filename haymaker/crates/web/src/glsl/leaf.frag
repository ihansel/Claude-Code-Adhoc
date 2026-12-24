// Paper: a sheet as it is turned, and pictures cut out of a night and laid on
// the next one.
in vec2 vU;
uniform sampler2D uLeaf;
uniform vec2 uPx;     // a pixel of the canvas
uniform vec3 uPage[5];
uniform float uFold;  // how far the sheet has been lifted by its corner; below zero it lies flat
uniform vec4 uPane, uSkew, uFrom;  // the cut, as for printing, and what of the album shows in it: middle and scale
layout(location=0) out vec4 oC;
void main() {
  vec2 q = gl_FragCoord.xy * uPx.y * 1080.;
  float tooth = noise(q * .55) * .5 + noise(q * 1.15 + 9.) * .5 - .5;
#ifdef CUT
  float b = pane(vU, uPane, uSkew, uPx) + (noise(q * .013) - .5) * 1.6;
  if (b < 0.) discard;
  vec3 c = texture(uLeaf, uFrom.xy + (vU - uPane.xy) * uFrom.zw).rgb;
  oC = vec4(mix(c, uPage[0], smoothstep(4.6, 3.6, b)), 1.);
#else
  vec3 flat_ = texture(uLeaf, vU).rgb;
  if (uFold < 0.) { oC = vec4(flat_, 1.); return; }
  float a = uPx.y / uPx.x;
  vec2 p = vU * vec2(a, 1.), n = normalize(vec2(-1., .36 - .30 * uFold));
  float d = dot(p - vec2(a, 0.), n), f = uFold * 2.2 + (noise(vec2(p.y * 2.3, 4.)) - .5) * .012;
  // Beneath the lifted part lies the next page, in its shade.
  if (d < f) { float k = .62 * exp((d - f) * 9.); oC = vec4(uPage[0] * k, k); return; }
  // The part of the sheet that has come over lies face down here.
  vec2 s = p - 2. * (d - f) * n, o = max(-s, s - vec2(a, 1.)); float out_ = max(o.x, o.y), w = uPx.y;
  float back = smoothstep(w, -w, out_), bend = d - f;
  vec3 c = flat_ * mix(1., 1. - .55 * exp(-max(out_, 0.) * 22.), step(.0001, uFold));
  // Its back: bare paper, the ink ghosting through, a gleam along the bend.
  vec3 bare = uPage[3] * (1. + tooth * .10) * (.70 + .34 * smoothstep(.0, .10, bend) - .16 * smoothstep(.10, .9, bend)) * (1. - .10 * (1. - lum(texture(uLeaf, s / vec2(a, 1.)).rgb)));
  bare = mix(bare, uPage[0], smoothstep(3. * w, 2. * w, abs(out_)));
  oC = vec4(mix(c, bare, back), 1.);
#endif
}
