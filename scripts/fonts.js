const fs = require('fs'), path = require('path');
for (const n of ['play', 'exo-2', 'bebas-neue']) {
  const from = path.join('node_modules', '@fontsource', n), to = path.join('src', 'fonts', n);
  fs.rmSync(to, { recursive: true, force: true });
  fs.cpSync(from, to, { recursive: true, filter: p => fs.statSync(p).isDirectory() || /\.(css|woff2)$/.test(p) });
}
console.log('fonts copied');
