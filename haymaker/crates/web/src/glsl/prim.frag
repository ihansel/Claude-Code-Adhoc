in vec2 vU;
in float vD;
flat in vec4 vB, vC, vP;
uniform float uT;
uniform vec2 uRes;
uniform vec3 uLens, uAmb;
uniform sampler2D uDepth;
layout(location=0) out vec4 oC;
float far(vec2 p) { float d = texture(uDepth, p).r * 2. - 1.; return 270. / (91.5 - d * 88.5); }
void main() {
  vec2 u = vU;
  float r = length(u), a = 0., pr = vP.x, life = vP.y, hot = vP.z;
  float add = step(.75, vP.w), seed = (vP.w - add) * 2.;
  if (vP.w >= .5 && vP.w < .75) { add = .0; }
  vec3 c = vC.rgb;
  float aa = fwidth(r) * 1.2 + .002;
  int k = int(vB.w + .5);
  float soft = .12;
  if (k == 0) { a = max(0., 1. - r); a = a * a * (1.6 - .6 * a); soft = .5; }
  else if (k == 1) a = smoothstep(1., 1. - aa, r);
  else if (k == 2) { float e = pr, i = 1. - e; a = smoothstep(1., 1. - aa, r) * smoothstep(i - .25 * e, i + e * .5, r); c = mix(c, vec3(1.), smoothstep(.5, 1., (r - i) / e) * .7); }
  else if (k == 3) { float e = abs(u.x) * abs(u.y) * 14. + r * .85; a = smoothstep(.85, .30, e); c = mix(vec3(1.), c, smoothstep(.10, .50, e)); }
  else if (k == 4) {
    // Smoke: a noisy ball, lit from above.
    vec2 q = u * 1.5 + seed * 17.; float n = noise(q * 1.7 + life * .8) * .6 + noise(q * 4.1 - life) * .4;
    float e = r * 1.10 + (n - .5) * (.75 + life * .8);
    a = smoothstep(1., .55, e) * (1. - life) * (1. - life * .3);
    float up = u.y * .5 + n * .9;
    c *= (uAmb * mix(.45, 1.25, smoothstep(.0, 1., up))); soft = .35;
  }
  else if (k == 5) { float e = abs(u.y) / max(.02, 1. - abs(u.x)); a = smoothstep(1., .5, e); c = mix(vec3(1.), c, smoothstep(.05, .7, e)); }
  else if (k == 6) { vec2 e = smoothstep(vec2(1.), vec2(1.) - fwidth(u) * 1.5, abs(u)); a = e.x * e.y; }
  else if (k == 7) { float y = .5 - u.y * .5, w = mix(pr, 1., y); a = pow(max(0., 1. - abs(u.x) / w), 1.5) * (1. - y) * (1. - y) * smoothstep(0., .04, y) * (.75 + .35 * noise(vec2(u.x * 3. + uT * .3, y * 5. - uT * .5))); soft = .7; }
  else if (k == 8) {
    // Impact: uneven spikes thrown out of a white heart.
    float an = atan(u.y, u.x), sp = 7. + floor(seed * 5.), id = floor(an / 6.2832 * sp + seed * 9.), f = fract(an / 6.2832 * sp + seed * 9.) - .5;
    float len = .50 + .50 * hash(vec2(id, seed * 77.)), w = (1. - abs(f) * 2.);
    float lim = mix(.30, len, w * w * w) * mix(.55, 1., min(1., life * 5.));
    float hole = max(0., life * 1.45 - .30);
    a = smoothstep(lim, lim - .05 - aa, r) * smoothstep(hole - .03, hole + .10, r);
    c = mix(vec3(1.), c, smoothstep(.15, .75, r / lim)); hot += .6 * (1. - r);
  }
  else if (k == 9) { float e = length(u * vec2(1., 1.) - vec2(-.35, 0.)), i = length(u - vec2(-.62, 0.)); a = smoothstep(1., 1. - aa, r) * smoothstep(.96, 1.04, i * (1. + life * .25)); c = mix(vec3(1.), c, smoothstep(1.25, 1., i)); }
  else if (k == 10) {
    float t = floor(uT * 30.), x = u.x; float j = 0., m = 1., q = 3.;
    for (int i = 0; i < 4; i++) { j += (noise(vec2(x * q + seed * 40., t * 1.7 + seed * 9. + float(i))) - .5) * m; m *= .5; q *= 2.3; }
    float e = abs(u.y - j * 1.4 * (1. - x * x)); a = smoothstep(.10, .02, e) + smoothstep(.55, .0, e) * .28; a *= smoothstep(1., .85, abs(x)); c = mix(vec3(1.), c, smoothstep(.02, .10, e));
  }
  else if (k == 11) {
    float y = u.y * .5 + .5, n = fbm(vec2(u.x * 1.7 + seed * 9., y * 1.9 - uT * 2.2 + seed * 5.));
    float w = (1. - y) * .95 + .05, e = abs(u.x + (n - .5) * .9 * y) / w + y * .75 - n * 1.05 + .1;
    a = smoothstep(.75, .35, e) * smoothstep(0., .06, y);
    c = mix(vec3(1., .92, .62) * 1.6, mix(c, c * vec3(1., .35, .25), smoothstep(.35, .75, e)), smoothstep(-.35, .35, e));
  }
  else if (k == 12) { float e = abs(u.x) + abs(u.y); a = smoothstep(1., 1. - aa * 2., e); }
  else if (k == 13) {
    float y = u.y * .5 + .5, x = u.x / (.55 + .45 * y), n = noise(vec2(x * 6. + seed * 31., seed * 7.));
    float top = (.25 + .75 * n) * sin(min(1., life * 1.6) * 3.14159); float e = top - y;
    a = smoothstep(0., .06, e) * smoothstep(1., .8, abs(x)) * (1. - life) * (.35 + .65 * smoothstep(.25, .0, e)); c = c * (lum(uAmb) * 1.3 + .10) * 1.15; a *= .55;
  }
  else if (k == 14) { float n = noise(vec2(atan(u.y, u.x) * 5. + seed * 20., life * 2.)); float e = 1. - r; a = smoothstep(0., .03, e) * smoothstep(.42 * (1. - life * .6), .0, e) * (.5 + .7 * n) * (1. - life); c = mix(c, vec3(1.), smoothstep(.12, .0, e) * .6); }
  else if (k == 15) { float y = u.y / max(.04, 1. - u.x * u.x); a = smoothstep(1., .0, abs(y)) * smoothstep(-1., -.2, u.x + 1. - life * 2.); c = mix(vec3(1.), c, smoothstep(.0, .55, abs(y))); hot += 1.; }
  a *= vC.a;
  if (uLens.z < .5) {
    float z = far(gl_FragCoord.xy / uRes);
    a *= vB.w == 14. || soft < .2 ? step(vD - .35, z) : clamp((z - vD + soft * .5) / soft, 0., 1.);
    if (a <= .002) discard;
    c = lin(c) * (1. + hot * 2.4);
  } else if (a <= .002) discard;
  oC = vec4(c * a, a * (1. - add));
}
