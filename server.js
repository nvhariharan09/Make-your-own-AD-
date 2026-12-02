// Standalone Node.js & InstaBox Live Server for Make Your Own AD (v39)
// Works locally (`node server.js`) AND inside an InstaBox Cloud Machine (`instabox port publish myoad 3000`)
const http = require('http');
const fs = require('fs');
const path = require('path');
const url = require('url');
const usersApiHandler = require('./api/users.js');

const PORT = process.env.PORT || 3000;
const HOST = process.env.HOST || '0.0.0.0';

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.sh': 'text/plain; charset=utf-8'
};

const server = http.createServer(async (req, res) => {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Methods', 'GET, POST, PUT, OPTIONS');
  res.setHeader('Access-Control-Allow-Headers', 'Content-Type, Authorization, X-API-Key');

  if (req.method === 'OPTIONS') {
    res.statusCode = 200;
    return res.end();
  }

  const parsedUrl = url.parse(req.url, true);
  const pathname = parsedUrl.pathname;

  // Healthcheck & InstaBox Status Endpoint (/api/health)
  if (pathname === '/api/health') {
    res.setHeader('Content-Type', 'application/json; charset=utf-8');
    return res.end(JSON.stringify({
      ok: true,
      service: 'MakeYourOwnAD InstaBox Live Server v39',
      persistentDisk: fs.existsSync('/data') ? '/data' : 'local',
      timestamp: new Date().toISOString()
    }));
  }

  // Handle Live Server User API (/api/users)
  if (pathname === '/api/users' || pathname === '/api/users/') {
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

server.listen(PORT, HOST, () => {
  console.log(`====================================================`);
  console.log(`📦 Make Your Own AD — InstaBox Live Server v39`);
  console.log(`🌐 Listening on:    http://${HOST}:${PORT}`);
  console.log(`🗄️ Live Users API:  http://${HOST}:${PORT}/api/users`);
  console.log(`💾 Persistent DB:   ${fs.existsSync('/data') ? '/data/myoad_users_live_db.json' : path.join(__dirname, 'users-db.json')}`);
  console.log(`====================================================`);
});
