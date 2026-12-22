// node --test src/lib/*.test.ts: the intro's sound against what the app's makes (desktop/src/intro.rs).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { FLASH, LENGTH, RATE, sound } from './intro.ts';

test('sound: as long as the intro, peaking at 0.85, silent at the end', () => {
  const s = sound();
  assert.equal(s.length, Math.floor(LENGTH * RATE));
  const peak = s.reduce((p, v) => Math.max(p, Math.abs(v)), 0);
  assert.ok(Math.abs(peak - 0.85) < 1e-3, `peak ${peak}`);
  assert.ok(Math.abs(s[s.length - 1]) < 1e-3);
});

test('sound: loudest at the flash, quiet before the charge builds', () => {
  const s = sound();
  const loudness = (from: number, to: number) => {
    let sum = 0;
    for (let at = Math.floor(from * RATE); at < to * RATE; at++) sum += s[at] ** 2;
    return Math.sqrt(sum / ((to - from) * RATE));
  };
  assert.ok(loudness(FLASH, FLASH + 0.2) > 2 * loudness(0, 0.2));
  assert.ok(loudness(FLASH, FLASH + 0.2) > loudness(2.4, 2.6));
});
