float bayer(vec2 p) {
  ivec2 i = ivec2(p) & 3;
  int v = i.x ^ i.y;
  int m = ((v & 1) << 3) | ((i.y & 1) << 2) | ((v & 2)) | ((i.y & 2) >> 1);
  return (float(m) + .5) / 16.;
}
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) { return noise(p) * .5 + noise(p * 2.03 + 7.1) * .27 + noise(p * 4.1 + 3.3) * .15 + noise(p * 8.3) * .08; }
