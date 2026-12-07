import assert from 'node:assert/strict';
import { loadConfigFromFile } from '../client/node_modules/vite/dist/node/index.js';

process.env.TUNNEL = '1';
const { config } = await loadConfigFromFile({ command: 'serve', mode: 'development' }, 'client/vite.config.ts');
assert(!config.plugins.some((plugin) => plugin.name === 'private-tile-atlas'));
assert.deepEqual(config.server.allowedHosts, ['.trycloudflare.com', '.ts.net']);
for (const pattern of ['**/assets-private/**', '**/dev-assets/**', '.env', '.env.*', '*.pem', '*.key', '**/.git/**']) {
  assert(config.server.fs.deny.includes(pattern), `fs.deny misses ${pattern}`);
}
const expectedProxyKeys = ['/ws', '^/auth/', '^/me(/|$)', '^/shop(/|$)', '^/matchmaking/', '^/download(/|$)'];
assert.deepEqual(Object.keys(config.server.proxy), expectedProxyKeys);
assert.deepEqual(Object.keys(config.preview.proxy), expectedProxyKeys);
assert(!Object.keys(config.server.proxy).some((key) => key.includes('admin')), '/admin must stay local');
