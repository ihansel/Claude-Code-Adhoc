// The browser half of Haymaker: a hand-written WebGL2 binding, sound mixing,
// input, and a worker for heavy lifting. No libraries, no generated code.
'use strict';

function makeGL(canvas, mem) {
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: !!self.HAYMAKER_KEEP });
  if (!gl) throw new Error('This browser has no WebGL2.');
  const progs = [null], locs = [], texs = [null], targets = [null], meshes = [null];
  const td = new TextDecoder();
  const str = (p, n) => td.decode(new Uint8Array(mem().buffer, p, n));
  const quad = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, quad);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  let cur = 0;
  const shader = (type, src) => {
    const s = gl.createShader(type);
    gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
      const log = gl.getShaderInfoLog(s), n = +(/0:(\d+)/.exec(log) || [])[1];
      throw new Error('shader: ' + log + '\n' + src.split('\n').slice(Math.max(0, n - 3), n + 2).join('\n'));
    }
    return s;
  };
  const params = (kind, linear, wrap) => {
    const f = linear ? gl.LINEAR : gl.NEAREST, w = wrap ? gl.REPEAT : gl.CLAMP_TO_EDGE;
    gl.texParameteri(kind, gl.TEXTURE_MIN_FILTER, f); gl.texParameteri(kind, gl.TEXTURE_MAG_FILTER, f);
    gl.texParameteri(kind, gl.TEXTURE_WRAP_S, w); gl.texParameteri(kind, gl.TEXTURE_WRAP_T, w);
  };
  const newTex = (w, h, layers, linear, wrap) => {
    const t = gl.createTexture(), kind = layers ? gl.TEXTURE_2D_ARRAY : gl.TEXTURE_2D;
    gl.activeTexture(gl.TEXTURE7); gl.bindTexture(kind, t);
    if (layers) gl.texStorage3D(kind, 1, gl.RGBA8, w, h, layers); else gl.texStorage2D(kind, 1, gl.RGBA8, w, h);
    params(kind, linear, wrap);
    texs.push({ t, kind });
    return texs.length - 1;
  };
  return {
    gl_program(v, vl, f, fl) {
      const p = gl.createProgram();
      gl.attachShader(p, shader(gl.VERTEX_SHADER, str(v, vl)));
      gl.attachShader(p, shader(gl.FRAGMENT_SHADER, str(f, fl)));
      gl.linkProgram(p);
      if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error('link: ' + gl.getProgramInfoLog(p));
      progs.push(p); return progs.length - 1;
    },
    gl_use(p) { gl.useProgram(progs[p]); },
    gl_loc(p, n, l) { const u = gl.getUniformLocation(progs[p], str(n, l)); if (!u) return -1; locs.push(u); return locs.length - 1; },
    gl_f(l, n, a, b, c, d) { if (l < 0) return; const u = locs[l]; n === 1 ? gl.uniform1f(u, a) : n === 2 ? gl.uniform2f(u, a, b) : n === 3 ? gl.uniform3f(u, a, b, c) : gl.uniform4f(u, a, b, c, d); },
    gl_i(l, v) { if (l >= 0) gl.uniform1i(locs[l], v); },
    gl_v4(l, p, n) { if (l >= 0) gl.uniform4fv(locs[l], new Float32Array(mem().buffer, p, n * 4)); },
    gl_tex: newTex,
    gl_put(t, x, y, layer, w, h, p) {
      const o = texs[t], px = new Uint8Array(mem().buffer, p, w * h * 4);
      gl.activeTexture(gl.TEXTURE7); gl.bindTexture(o.kind, o.t);
      if (o.kind === gl.TEXTURE_2D_ARRAY) gl.texSubImage3D(o.kind, 0, x, y, layer, w, h, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
      else gl.texSubImage2D(o.kind, 0, x, y, w, h, gl.RGBA, gl.UNSIGNED_BYTE, px);
    },
    gl_free(t) { if (texs[t]) { gl.deleteTexture(texs[t].t); texs[t] = null; } },
    gl_bind(u, t) { gl.activeTexture(gl.TEXTURE0 + u); const o = texs[t]; if (o) gl.bindTexture(o.kind, o.t); },
    gl_target(w, h, n, linear) {
      const fb = gl.createFramebuffer(), ids = [], att = [];
      gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
      for (let i = 0; i < n; i++) {
        ids.push(newTex(w, h, 0, linear, 0)); att.push(gl.COLOR_ATTACHMENT0 + i);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, texs[ids[i]].t, 0);
      }
      gl.drawBuffers(att);
      targets.push({ fb, w, h, ids }); return targets.length - 1;
    },
    gl_target_tex(t, i) { return targets[t].ids[i]; },
    gl_into(t, clear, r, g, b, a) {
      const o = targets[t];
      gl.bindFramebuffer(gl.FRAMEBUFFER, o ? o.fb : null);
      gl.viewport(0, 0, o ? o.w : canvas.width, o ? o.h : canvas.height);
      if (clear) {
        if (o && o.ids.length > 1) { gl.clearBufferfv(gl.COLOR, 0, [r, g, b, a]); gl.clearBufferfv(gl.COLOR, 1, [0, 0, 0, 1]); }
        else { gl.clearColor(r, g, b, a); gl.clear(gl.COLOR_BUFFER_BIT); }
      }
    },
    gl_mesh(stride, attrs, n, inst) {
      const vao = gl.createVertexArray(), buf = gl.createBuffer();
      gl.bindVertexArray(vao);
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
      gl.bindVertexArray(null);
      meshes.push({ vao, buf, cap: 0 }); return meshes.length - 1;
    },
    gl_draw(m, p, len, verts, inst) {
      const o = meshes[m], d = new Float32Array(mem().buffer, p, len);
      gl.bindBuffer(gl.ARRAY_BUFFER, o.buf);
      if (len > o.cap) o.cap = len * 2;
      gl.bufferData(gl.ARRAY_BUFFER, o.cap * 4, gl.STREAM_DRAW);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, d);
      gl.bindVertexArray(o.vao);
      if (inst) gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, verts, inst); else gl.drawArrays(gl.TRIANGLES, 0, verts);
      gl.bindVertexArray(null);
    },
    gl_blend(m) {
      if (m === cur) return; cur = m;
      if (!m) { gl.disable(gl.BLEND); return; }
      gl.enable(gl.BLEND);
      gl.blendEquation(m === 2 ? gl.MAX : gl.FUNC_ADD);
      if (m === 3) gl.blendFunc(gl.DST_COLOR, gl.ZERO); else gl.blendFunc(gl.ONE, m === 2 ? gl.ONE : gl.ONE_MINUS_SRC_ALPHA);
    },
  };
}
