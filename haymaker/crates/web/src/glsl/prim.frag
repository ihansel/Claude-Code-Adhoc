in vec2 vU;
flat in vec4 vA0, vA1, vA2, vA3;
uniform float uT;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oGlow;
void main() {
  vec2 u = vU;
  float r = length(u), by = bayer(gl_FragCoord.xy), a = 0., seed = vA1.z, pr = vA3.x, life = vA3.y;
  vec3 c = vA2.rgb;
  int k = int(vA1.y + .5);
  if (k == 0) { a = max(0., 1. - r); a = floor(a * a * 7. + by * .9) / 7.; }
  else if (k == 1) a = step(r, 1.);
  else if (k == 2) { float e = pr; a = step(r, 1.) * step(1. - e, r); if (r > 1. - e * .45 && r < 1.) c = mix(c, vec3(1.), .6); }
  else if (k == 3) { float e = abs(u.x) * abs(u.y) * 9. + r * .55; a = step(e, .55); c = mix(vec3(1.), c, smoothstep(.10, .42, e)); }
  else if (k == 4) { float n = noise(u * 2.6 + seed * 17.) * .55; float e = r + n * (.5 + life * .9); a = step(e, 1. - life * .35); if (u.y > .15 - n) c *= .72; }
  else if (k == 5) { float e = abs(u.y) / max(.02, 1. - abs(u.x)); a = step(e, 1.) ; c = mix(vec3(1.), c, smoothstep(.1, .6, e)); }
  else if (k == 6) a = 1.;
  else if (k == 7) { float y = u.y * .5 + .5; float w = mix(pr, 1., y); a = max(0., 1. - abs(u.x) / w) * (1. - y) ; a = floor(a * 6. + by) / 6.; }
  else if (k == 8) { float an = atan(u.y, u.x); float sp = .42 + .58 * pow(abs(sin(an * (3. + floor(seed * 3.)) + seed * 20.)) , 3.) * (.6 + .4 * noise(vec2(an * 3., seed * 9.))); float e = r / sp; a = step(e, 1.) * step(life * 1.1 - .25, e); c = mix(vec3(1.), c, smoothstep(.25, .8, e)); }
  else if (k == 9) { vec2 q = u - vec2(-.35, 0.); float e = length(q * vec2(.85, 1.)); float in2 = length(u - vec2(-.62, 0.)); a = step(r, 1.) * step(.98 , in2 * (1. + life * .25)); c = mix(vec3(1.), c, smoothstep(1.2, .98, in2)); }
  else if (k == 10) { float j = (noise(vec2(u.x * 5. + seed * 40., floor(uT * 24.) + seed)) - .5) * 1.5 * (1. - u.x * u.x); float e = abs(u.y - j); a = step(e, .16); c = mix(vec3(1.), c, step(.07, e)); }
  else if (k == 11) { float y = u.y * .5 + .5; float n = noise(vec2(u.x * 2.4 + seed * 9., y * 2.2 + uT * 3.6 + seed * 5.)); float e = abs(u.x) / (y * .9 + .05) + (1. - y) * .5 - n * .8; a = step(e, .55); c = e < .02 ? vec3(1., .95, .7) : e < .25 ? mix(c, vec3(1., .8, .3), .6) : c; a *= step(.03, y); }
  else if (k == 12) { a = step(abs(u.x) + abs(u.y), 1.); }
  a *= vA2.a;
  if (vA1.w < .5 && a < .999) a = step(k == 4 || k == 1 ? .30 + .55 * noise(gl_FragCoord.xy * .28 + seed * 9.) : by, a);
  if (a <= 0.) discard;
  oCol = vec4(c * a, a * (1. - vA1.w));
  oGlow = vec4(c * a * vA3.z, a * (1. - vA1.w));
}
