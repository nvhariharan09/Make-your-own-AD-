// Standalone Node.js Live Server for Make Your Own AD (v35)
// Run with: node server.js (Zero external dependencies required!)
const http = require('http');
const fs = require('fs');
const path = require('path');
const url = require('url');
const usersApiHandler = require('./api/users.js');

const PORT = process.env.PORT || 3000;

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon'
};

const server = http.createServer(async (req, res) => {
  const parsedUrl = url.parse(req.url, true);
  const pathname = parsedUrl.pathname;

  // Handle Live Server User API (/api/users)
  if (pathname === '/api/users') {
    req.query = parsedUrl.query || {};
    let bodyStr = '';
    req.on('data', chunk => { bodyStr += chunk.toString(); });
    req.on('end', async () => {
      try {
        req.body = bodyStr ? JSON.parse(bodyStr) : {};
      } catch (e) {
        req.body = {};
      }
      res.status = (code) => { res.statusCode = code; return res; };
      res.json = (obj) => {
        res.setHeader('Content-Type', 'application/json; charset=utf-8');
        res.end(JSON.stringify(obj));
      };
      await usersApiHandler(req, res);
    });
    return;
  }

  // Serve Static Files (index.html, manifest.json, sw.js, privacy-policy.html)
  let safePath = pathname === '/' ? '/index.html' : pathname;
  let filePath = path.join(__dirname, safePath);

  if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    filePath = path.join(__dirname, 'index.html');
  }

  const ext = path.extname(filePath).toLowerCase();
  res.setHeader('Content-Type', MIME_TYPES[ext] || 'application/octet-stream');
  fs.createReadStream(filePath).pipe(res);
});

server.listen(PORT, () => {
  console.log(`====================================================`);
  console.log(`🚀 Make Your Own AD — Live Server Running!`);
  console.log(`🌐 Website URL:     http://localhost:${PORT}`);
  console.log(`🗄️ Live Users API:  http://localhost:${PORT}/api/users`);
  console.log(`💾 Database File:   ${path.join(__dirname, 'users-db.json')}`);
  console.log(`====================================================`);
});
