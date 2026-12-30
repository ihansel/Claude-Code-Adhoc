// The browser half of Haymaker: a hand-written WebGL2 binding. No libraries,
// no generated code.
'use strict';

function makeGL(canvas, mem) {
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: !!self.HAYMAKER_KEEP });
  if (!gl) throw new Error('This browser has no WebGL2.');
  // Without float targets the picture still works, with flatter highlights.
  const wide = () => !!(gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'));
  const hdr = wide();
  const progs = [null], locs = [], texs = [null], targets = [null], meshes = [null], geos = [null];
  // One view of the engine's memory each, made again only when it grows.
  let f32 = new Float32Array(0), u8 = new Uint8Array(0);
  const F = () => (f32.length && f32.buffer === mem().buffer ? f32 : f32 = new Float32Array(mem().buffer));
  const B = () => (u8.length && u8.buffer === mem().buffer ? u8 : u8 = new Uint8Array(mem().buffer));
  const td = new TextDecoder();
  const str = (p, n) => td.decode(new Uint8Array(mem().buffer, p, n));
  let quad;
  const start = () => {
    quad = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, quad);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  };
  start();
  const FMT = [
    [gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE],
    [gl.RGBA32F, gl.RGBA, gl.FLOAT],
    hdr ? [gl.RGBA16F, gl.RGBA, gl.HALF_FLOAT] : [gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE],
    [gl.DEPTH_COMPONENT24, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT],
    [gl.R8, gl.RED, gl.UNSIGNED_BYTE],
  ];
  const most = Math.min(4, hdr ? (gl.getInternalformatParameter(gl.RENDERBUFFER, gl.RGBA16F, gl.SAMPLES) || [0])[0] || 0 : 4);
  let state = [-1, -1, -1, -1, -1], vao = null, stat = { calls: 0, tris: 0 };
  const shader = (type, src) => {
    const s = gl.createShader(type);
    gl.shaderSource(s, src); gl.compileShader(s);
    return s;
  };
  const complain = (s, src) => {
    if (gl.getShaderParameter(s, gl.COMPILE_STATUS)) return;
    const log = gl.getShaderInfoLog(s) || '', n = +(/0:(\d+)/.exec(log) || [])[1];
    throw new Error('shader: ' + log + '\n' + src.split('\n').slice(Math.max(0, n - 3), n + 2).join('\n'));
  };
  const newTex = (w, h, layers, fmt, linear, wrap, mips) => {
    const t = gl.createTexture(), kind = layers ? gl.TEXTURE_2D_ARRAY : gl.TEXTURE_2D;
    const lv = mips ? 1 + Math.floor(Math.log2(Math.max(w, h))) : 1;
    gl.activeTexture(gl.TEXTURE15); gl.bindTexture(kind, t);
    if (layers) gl.texStorage3D(kind, lv, FMT[fmt][0], w, h, layers); else gl.texStorage2D(kind, lv, FMT[fmt][0], w, h);
    const f = linear ? gl.LINEAR : gl.NEAREST, r = wrap ? gl.REPEAT : gl.CLAMP_TO_EDGE;
    gl.texParameteri(kind, gl.TEXTURE_MIN_FILTER, mips ? gl.LINEAR_MIPMAP_LINEAR : f); gl.texParameteri(kind, gl.TEXTURE_MAG_FILTER, f);
    gl.texParameteri(kind, gl.TEXTURE_WRAP_S, r); gl.texParameteri(kind, gl.TEXTURE_WRAP_T, r);
    if (fmt === 3 && linear) { gl.texParameteri(kind, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(kind, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL); }
    texs.push({ t, kind, fmt, mips });
    return texs.length - 1;
  };
  const on = (v) => { if (v !== vao) { gl.bindVertexArray(v); vao = v; } };
  const slot = (list, o) => { for (let i = 1; i < list.length; i++) if (!list[i]) { list[i] = o; return i; } list.push(o); return list.length - 1; };
  gl.stat = stat;
  const gauge = makeGauge(gl);
  return {
    stat, gauge,
    // A lost card has come back with nothing on it, and with every extension
    // to be asked for again. The engine forgets its numbers at the same time.
    reset() {
      for (const l of [progs, texs, targets, meshes, geos]) l.length = 1;
      locs.length = 0; vao = null; state = [-1, -1, -1, -1, -1];
      wide(); start(); gauge.reset();
    },
    gl_mark: gauge.mark,
    gl_program(v, vl, f, fl) {
      const p = gl.createProgram(), vs = str(v, vl), fs = str(f, fl);
      const a = shader(gl.VERTEX_SHADER, vs), b = shader(gl.FRAGMENT_SHADER, fs);
      gl.attachShader(p, a); gl.attachShader(p, b);
      gl.linkProgram(p);
      progs.push({ p, a, b, vs, fs, ok: false }); return progs.length - 1;
    },
    gl_program_free(p) { const o = progs[p]; if (!o) return; gl.deleteShader(o.a); gl.deleteShader(o.b); gl.deleteProgram(o.p); progs[p] = null; },
    gl_use(p) {
      const o = progs[p];
      if (!o.ok) {
        if (!gl.getProgramParameter(o.p, gl.LINK_STATUS)) { complain(o.a, o.vs); complain(o.b, o.fs); throw new Error('link: ' + gl.getProgramInfoLog(o.p)); }
        o.ok = true;
      }
      gl.useProgram(o.p);
    },
    gl_loc(p, n, l) { const u = gl.getUniformLocation(progs[p].p, str(n, l)); if (!u) return -1; locs.push(u); return locs.length - 1; },
    gl_f(l, n, p) { const u = locs[l], d = F(), at = p >> 2; if (n === 1) gl.uniform1fv(u, d, at, 1); else if (n === 4) gl.uniform4fv(u, d, at, 4); else if (n === 3) gl.uniform3fv(u, d, at, 3); else gl.uniform2fv(u, d, at, 2); },
    gl_i(l, v) { gl.uniform1i(locs[l], v); },
    gl_v4(l, p, n) { gl.uniform4fv(locs[l], F(), p >> 2, n * 4); },
    gl_m4(l, p) { gl.uniformMatrix4fv(locs[l], false, F(), p >> 2, 16); },
    gl_tex: newTex,
    gl_put(t, x, y, layer, w, h, p) {
      const o = texs[t], f = FMT[o.fmt][1], ty = FMT[o.fmt][2], fl = o.fmt === 1, px = fl ? F() : B(), at = fl ? p >> 2 : p;
      gl.activeTexture(gl.TEXTURE15); gl.bindTexture(o.kind, o.t);
      if (o.kind === gl.TEXTURE_2D_ARRAY) gl.texSubImage3D(o.kind, 0, x, y, layer, w, h, 1, f, ty, px, at);
      else gl.texSubImage2D(o.kind, 0, x, y, w, h, f, ty, px, at);
      if (o.mips) gl.generateMipmap(o.kind);
    },
    gl_free(t) { if (texs[t]) { gl.deleteTexture(texs[t].t); texs[t] = null; } },
    gl_bind(u, t) { gl.activeTexture(gl.TEXTURE0 + u); const o = texs[t]; if (o) gl.bindTexture(o.kind, o.t); else gl.bindTexture(gl.TEXTURE_2D, null); },
    // fmt -1: depth only. depth: 0 none, 1 plain, 2 compared (for shadows).
    gl_target(w, h, fmt, samples, depth, linear) {
      const o = { w, h, tex: 0, dep: 0, ms: null, fb: gl.createFramebuffer() }, dead = [];
      samples = Math.min(samples, most);
      gl.bindFramebuffer(gl.FRAMEBUFFER, o.fb);
      if (fmt >= 0) { o.tex = newTex(w, h, 0, fmt, linear, 0, 0); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texs[o.tex].t, 0); }
      else { gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); }
      if (depth) { o.dep = newTex(w, h, 0, 3, depth === 2, 0, 0); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, texs[o.dep].t, 0); }
      if (samples > 1) {
        o.ms = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, o.ms);
        const rb = (f, at) => { const r = gl.createRenderbuffer(); dead.push(r); gl.bindRenderbuffer(gl.RENDERBUFFER, r); gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, f, w, h); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, at, gl.RENDERBUFFER, r); };
        rb(FMT[fmt][0], gl.COLOR_ATTACHMENT0); if (depth) rb(gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT);
      }
      // A second door to the same picture, for effects that need to read depth.
      if (depth && fmt >= 0) { o.over = gl.createFramebuffer(); const now = o.ms || o.fb; gl.bindFramebuffer(gl.FRAMEBUFFER, o.over); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texs[o.tex].t, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, now); }
      const st = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
      if (st !== gl.FRAMEBUFFER_COMPLETE) console.error('target', w, h, fmt, samples, depth, st.toString(16));
      o.dead = dead;
      return slot(targets, o);
    },
    gl_target_free(t) {
      const o = targets[t]; if (!o) return;
      for (const i of [o.tex, o.dep]) if (i && texs[i]) { gl.deleteTexture(texs[i].t); texs[i] = null; }
      for (const r of o.dead) gl.deleteRenderbuffer(r);
      gl.deleteFramebuffer(o.fb); if (o.over) gl.deleteFramebuffer(o.over); if (o.ms) gl.deleteFramebuffer(o.ms);
      targets[t] = null;
    },
    gl_target_tex(t, i) { return i ? targets[t].dep : targets[t].tex; },
    // what: 1 clears colour, 2 clears depth, 4 enters by the second door,
    // 8 says that all of it is about to be painted over
    gl_into(t, what, r, g, b, a) {
      const o = targets[t];
      gl.bindFramebuffer(gl.FRAMEBUFFER, o ? what & 4 ? o.over : o.ms || o.fb : null);
      gl.viewport(0, 0, o ? o.w : canvas.width, o ? o.h : canvas.height);
      if (what & 8) gl.invalidateFramebuffer(gl.FRAMEBUFFER, [gl.COLOR_ATTACHMENT0]);
      if (what & 3) {
        if (what & 2) { gl.depthMask(true); state[2] = 1; }
        gl.clearColor(r, g, b, a);
        gl.clear((what & 1 ? gl.COLOR_BUFFER_BIT : 0) | (what & 2 ? gl.DEPTH_BUFFER_BIT : 0));
      }
    },
    gl_view(x, y, w, h) { gl.viewport(x, y, w, h); },
    // Copies a window of one target, or of the canvas (0), into another.
    gl_snap(from, to, x, y, w, h, dx, dy, dw, dh) {
      const a = targets[from], b = targets[to]; if (!b) return;
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, a ? a.fb : null); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, b.fb);
      gl.blitFramebuffer(x, y, x + w, y + h, dx, dy, dx + dw, dy + dh, gl.COLOR_BUFFER_BIT, w === dw && h === dh ? gl.NEAREST : gl.LINEAR);
      gl.bindFramebuffer(gl.FRAMEBUFFER, a ? a.fb : null);
    },
    // Settle a many-sampled picture into its texture.
    // `h`: how much of it, from the foot. Depth nobody is going to read is
    // dropped, which on a phone saves carrying it out to memory.
    gl_resolve(t, depth, h) {
      const o = targets[t];
      if (!o.ms) { if (!depth) gl.invalidateFramebuffer(gl.FRAMEBUFFER, [gl.DEPTH_ATTACHMENT]); return; }
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, o.ms); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, o.fb);
      gl.blitFramebuffer(0, 0, o.w, h, 0, 0, o.w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      if (depth) gl.blitFramebuffer(0, 0, o.w, h, 0, 0, o.w, h, gl.DEPTH_BUFFER_BIT, gl.NEAREST);
      gl.invalidateFramebuffer(gl.READ_FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT]);
      gl.bindFramebuffer(gl.FRAMEBUFFER, o.fb);
    },
    // blend: 0 off 1 over 2 max 3 multiply; depth: 0 off 1 less-equal; cull: 0 none 1 back 2 front
    gl_state(blend, depth, write, cull, bias) {
      const s = state;
      if (blend !== s[0]) {
        s[0] = blend;
        if (!blend) gl.disable(gl.BLEND);
        else {
          gl.enable(gl.BLEND); gl.blendEquation(blend === 2 ? gl.MAX : gl.FUNC_ADD);
          if (blend === 3) gl.blendFunc(gl.DST_COLOR, gl.ZERO); else gl.blendFunc(gl.ONE, blend === 2 ? gl.ONE : gl.ONE_MINUS_SRC_ALPHA);
        }
      }
      if (depth !== s[1]) { s[1] = depth; if (depth) { gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); } else gl.disable(gl.DEPTH_TEST); }
      if (write !== s[2]) { s[2] = write; gl.depthMask(!!write); }
      if (cull !== s[3]) { s[3] = cull; if (cull) { gl.enable(gl.CULL_FACE); gl.cullFace(cull === 1 ? gl.BACK : gl.FRONT); } else gl.disable(gl.CULL_FACE); }
      if (bias !== s[4]) { s[4] = bias; if (bias) { gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(bias / 2, bias); } else gl.disable(gl.POLYGON_OFFSET_FILL); }
    },
    // Solid things: vertices of 40 bytes and 32-bit indices, sent once.
    gl_geo(v, vl, i, il) {
      const va = gl.createVertexArray(), vb = gl.createBuffer(), ib = gl.createBuffer();
      on(va);
      gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, new Uint8Array(mem().buffer, v, vl), gl.STATIC_DRAW);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(mem().buffer, i, il), gl.STATIC_DRAW);
      const at = (k, n, ty, norm, off) => { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, n, ty, norm, 40, off); };
      at(0, 3, gl.FLOAT, false, 0); at(1, 4, gl.BYTE, true, 12); at(2, 4, gl.UNSIGNED_BYTE, false, 16);
      at(3, 4, gl.UNSIGNED_BYTE, false, 20); at(4, 4, gl.UNSIGNED_BYTE, true, 24); at(5, 4, gl.SHORT, true, 28); at(6, 4, gl.BYTE, true, 36);
      on(null);
      return slot(geos, { va, vb, ib });
    },
    gl_geo_draw(g, from, n) { const o = geos[g]; if (!o) return; on(o.va); gl.drawElements(gl.TRIANGLES, n, gl.UNSIGNED_INT, from * 4); stat.calls++; stat.tris += n / 3; },
    gl_geo_free(g) { const o = geos[g]; if (!o) return; on(null); gl.deleteVertexArray(o.va); gl.deleteBuffer(o.vb); gl.deleteBuffer(o.ib); geos[g] = null; },
    // Streams of floats, sent every frame.
    gl_mesh(stride, attrs, n, inst) {
      const va = gl.createVertexArray(), buf = gl.createBuffer();
      on(va);
      let at = 0;
      if (inst) { gl.bindBuffer(gl.ARRAY_BUFFER, quad); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); at = 1; }
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      const a = new Uint8Array(mem().buffer, attrs, n);
      let off = 0;
      for (let i = 0; i < n; i++) {
        gl.enableVertexAttribArray(at + i); gl.vertexAttribPointer(at + i, a[i], gl.FLOAT, false, stride * 4, off);
        if (inst) gl.vertexAttribDivisor(at + i, 1);
        off += a[i] * 4;
      }
      on(null);
      meshes.push({ va, buf, cap: 0 }); return meshes.length - 1;
    },
    gl_draw(m, p, len, verts, inst) {
      const o = meshes[m];
      gl.bindBuffer(gl.ARRAY_BUFFER, o.buf);
      if (len > o.cap) o.cap = len * 2;
      gl.bufferData(gl.ARRAY_BUFFER, o.cap * 4, gl.STREAM_DRAW);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, F(), p >> 2, len);
      on(o.va);
      if (inst) gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, verts, inst); else gl.drawArrays(gl.TRIANGLES, 0, verts);
      stat.calls++;
    },
    gl_samples() { return most; },
  };
}
