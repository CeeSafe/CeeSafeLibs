// The oracle for `MimeTypes`: prints what the npm package mime-types 3.0.2 (over mime-db 1.54.0) answers for every
// extension and type in the list, in several spellings, and for awkward paths, one line each: `lookup` or
// `extensions`, the input's UTF-8 in hex, and the answer (`-` for none; extensions joined with commas).
//
//     npm install mime-types@3.0.2 mime-db@1.54.0 && node mime_types.js > ../../out/mime_types.txt

'use strict'
const mime = require('mime-types')
const db = require('mime-db')

const hex = (s) => Buffer.from(s, 'utf8').toString('hex') || '-'
const lines = []
const lookup = (input) => lines.push(`lookup\t${hex(input)}\t${mime.lookup(input) || '-'}`)
const extensions = (input) => {
  const all = mime.extensions[(/^\s*([^;\s]*)(?:;|\s|$)/.exec(input) || ['', ''])[1].toLowerCase()]
  lines.push(`extensions\t${hex(input)}\t${(all && all.length) ? all.join(',') : '-'}\t${mime.extension(input) || '-'}`)
}

for (const type of Object.keys(db)) {
  for (const ext of db[type].extensions || []) {
    for (const input of [ext, ext.toUpperCase(), '.' + ext, 'file.' + ext, 'a/b.c/file.' + ext.toUpperCase(),
      'file.' + ext + '/', '.' + ext + '.', 'x' + ext]) {
      lookup(input)
    }
  }
  for (const input of [type, type.toUpperCase(), '  ' + type + '; charset=utf-8', type + ' x', type + 'x']) {
    extensions(input)
  }
}
for (const input of ['', '.', '..', '...', '/', '//', 'a/', 'a/.', 'a/..', 'a/.htaccess', '.htaccess', 'a.b/c',
  'a/b.', 'file.', 'file..pdf', '.pdf', '..pdf', '...pdf', 'a/..pdf', 'a/...pdf', 'a/.b.pdf', 'pdf/', 'pdf//',
  'x/pdf', 'C:\\a\\b.PDF', 'a b.Pdf', 'é.png', 'file.tar.gz', '/.png', '.png/', 'a/b/c.json5', 'file.JPEG']) {
  lookup(input)
}
for (const input of ['', ' ', ';', 'text/html;', 'TEXT/HTML', '\ttext/plain', 'text/plain\t;x', 'nope/nope',
  'image/jpeg;q=1', 'application/octet-stream']) {
  extensions(input)
}
process.stdout.write(lines.join('\n') + '\n')
