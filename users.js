// Live Serverless User Registry Backend for Vercel (makeyourownad.vercel.app/api/users)
// Automatically saves, merges, and serves all user sign-ups, OTP logins, passwords, devices, and sign-in counts!
const fs = require('fs');
const path = require('path');

const INSTABOX_DATA_DB_PATH = fs.existsSync('/data') ? '/data/myoad_users_live_db.json' : '/tmp/myoad_users_live_db.json';
const TMP_DB_PATH = INSTABOX_DATA_DB_PATH;
const LOCAL_DB_PATH = path.join(process.cwd(), 'users-db.json');
const GLOBAL_KV_APP_CODE = '48d72652';
const DEFAULT_CHANNEL = 'myoad_live_hariharan09';

// In-memory cache across warm serverless invocations
let memoryUsersMap = {};

function readDiskDb() {
  try {
    if (fs.existsSync(TMP_DB_PATH)) {
      const data = JSON.parse(fs.readFileSync(TMP_DB_PATH, 'utf8'));
      if (data && typeof data === 'object') memoryUsersMap = { ...memoryUsersMap, ...data };
    }
  } catch (e) {}
  try {
    if (fs.existsSync(LOCAL_DB_PATH)) {
      const data = JSON.parse(fs.readFileSync(LOCAL_DB_PATH, 'utf8'));
      if (data && typeof data === 'object') memoryUsersMap = { ...data, ...memoryUsersMap };
    }
  } catch (e) {}
  return memoryUsersMap;
}

function writeDiskDb(usersMap) {
  memoryUsersMap = { ...usersMap };
  try {
    fs.writeFileSync(TMP_DB_PATH, JSON.stringify(memoryUsersMap, null, 2), 'utf8');
  } catch (e) {}
  try {
    fs.writeFileSync(LOCAL_DB_PATH, JSON.stringify(memoryUsersMap, null, 2), 'utf8');
  } catch (e) {}
}

function encodePayload(obj) {
  try {
    return Buffer.from(encodeURIComponent(JSON.stringify(obj)), 'utf8')
      .toString('base64')
      .replace(/\+/g, '-')
      .replace(/\//g, '_')
      .replace(/=+$/, '');
  } catch (e) {
    return '';
  }
}

function decodePayload(str) {
  try {
    if (!str || typeof str !== 'string') return null;
    let b64 = str.replace(/-/g, '+').replace(/_/g, '/');
    while (b64.length % 4) b64 += '=';
    const decodedUri = Buffer.from(b64, 'base64').toString('utf8');
    return JSON.parse(decodeURIComponent(decodedUri));
  } catch (e) {
    return null;
  }
}

function mergeUsers(remoteMap, localMap) {
  const merged = { ...(localMap || {}) };
  if (!remoteMap || typeof remoteMap !== 'object') return merged;
  Object.values(remoteMap).forEach(ru => {
    if (!ru || !ru.identifier) return;
    const id = ru.identifier;
    const lu = merged[id];
    if (!lu) {
      merged[id] = ru;
    } else {
      const rCount = parseInt(ru.signInCount || 0, 10);
      const lCount = parseInt(lu.signInCount || 0, 10);
      const rTime = ru.updatedAtMs || 0;
      const lTime = lu.updatedAtMs || 0;
      merged[id] = {
        ...lu,
        ...ru,
        password: (rTime >= lTime ? ru.password : lu.password) || ru.password || lu.password,
        signInCount: Math.max(rCount, lCount),
        lastSignIn: (rTime >= lTime ? ru.lastSignIn : lu.lastSignIn) || ru.lastSignIn || lu.lastSignIn,
        device: (rTime >= lTime ? ru.device : lu.device) || ru.device || lu.device || '📱 Mobile / Web',
        ipAddress: (rTime >= lTime ? ru.ipAddress : lu.ipAddress) || ru.ipAddress || lu.ipAddress || '',
        updatedAtMs: Math.max(rTime, lTime)
      };
    }
  });
  return merged;
}

module.exports = async (req, res) => {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Methods', 'GET, POST, PUT, OPTIONS');
  res.setHeader('Access-Control-Allow-Headers', 'Content-Type, Authorization, X-API-Key');

  if (req.method === 'OPTIONS') {
    return res.status(200).end();
  }

  const channel = ((req.query && req.query.channel) || DEFAULT_CHANNEL).replace(/[^a-zA-Z0-9_-]/g, '_');
  const clientIp = (req.headers['x-forwarded-for'] || req.socket?.remoteAddress || '').split(',')[0].trim();

  // Read local disk + memory DB
  let currentUsers = readDiskDb();

  // Also pull from persistent cloud KV mirror so cold starts never lose users
  try {
    const kvRes = await fetch(`https://keyvalue.immanuel.co/api/KeyVal/GetValue/${GLOBAL_KV_APP_CODE}/${channel}`);
    if (kvRes.ok) {
      const rawVal = await kvRes.json();
      const cloudMap = decodePayload(rawVal);
      if (cloudMap && typeof cloudMap === 'object') {
        currentUsers = mergeUsers(cloudMap, currentUsers);
      }
    }
  } catch (e) {}

  if (req.method === 'POST' || req.method === 'PUT') {
    const body = typeof req.body === 'string' ? JSON.parse(req.body || '{}') : (req.body || {});
    if (body.user && body.user.identifier) {
      const u = body.user;
      u.ipAddress = clientIp || u.ipAddress || '';
      u.updatedAtMs = Date.now();
      currentUsers = mergeUsers({ [u.identifier]: u }, currentUsers);
    }
    if (body.users && typeof body.users === 'object') {
      currentUsers = mergeUsers(body.users, currentUsers);
    }

    writeDiskDb(currentUsers);

    // Mirror updated user registry to cloud KV store
    try {
      const encoded = encodePayload(currentUsers);
      if (encoded) {
        await fetch(`https://keyvalue.immanuel.co/api/KeyVal/UpdateValue/${GLOBAL_KV_APP_CODE}/${channel}/${encoded}`, {
          method: 'POST'
        });
      }
    } catch (e) {}

    return res.status(200).json({
      ok: true,
      server: 'MakeYourOwnAD InstaBox Live Server v39',
      totalUsers: Object.keys(currentUsers).length,
      totalSignIns: Object.values(currentUsers).reduce((acc, u) => acc + (parseInt(u.signInCount || 1, 10)), 0),
      users: currentUsers,
      timestamp: new Date().toISOString()
    });
  }

  writeDiskDb(currentUsers);
  return res.status(200).json({
    ok: true,
    server: 'MakeYourOwnAD InstaBox Live Server v39',
    totalUsers: Object.keys(currentUsers).length,
      totalSignIns: Object.values(currentUsers).reduce((acc, u) => acc + (parseInt(u.signInCount || 1, 10)), 0),
    users: currentUsers,
    timestamp: new Date().toISOString()
  });
};
