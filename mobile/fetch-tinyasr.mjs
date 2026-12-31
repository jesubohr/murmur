import {readFileSync, mkdirSync, writeFileSync, existsSync} from 'node:fs';
import {dirname} from 'node:path';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';

const revision = 'c2e03f26442ab2e4b9e14c3919a85eede2f86d84';
const files = readFileSync('tinyasr.lock','utf8').trim().split(/\r?\n/);
async function worker() {
  while (files.length) {
    const [, , hash, path] = files.shift().split(/\s+/);
    const target = 'tinyasr/' + path;
    const data = existsSync(target) ? readFileSync(target) : execFileSync('curl.exe',
      ['-fsSL','--retry','3','https://raw.githubusercontent.com/dkaraush/tinyasr/' + revision + '/' + path],
      {maxBuffer: 50000000});
    const actual = createHash('sha1').update('blob ' + data.length + '\0').update(data).digest('hex');
    if (actual !== hash) throw Error('Unexpected file: ' + path);
    mkdirSync(dirname(target), {recursive:true});
    if (!existsSync(target)) writeFileSync(target, data);
  }
}
await worker();

