import assert from 'node:assert/strict';
import { loadConfigFromFile } from '../client/node_modules/vite/dist/node/index.js';

process.env.TUNNEL = '1';
const { config } = await loadConfigFromFile({ command: 'serve', mode: 'development' }, 'client/vite.config.ts');
assert(!config.plugins.some((plugin) => plugin.name === 'private-tile-atlas'));
assert.deepEqual(config.server.allowedHosts, ['.trycloudflare.com']);
