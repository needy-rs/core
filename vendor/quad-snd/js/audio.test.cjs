const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { runInNewContext } = require('node:vm');

const script = readFileSync(`${__dirname}/audio.js`, 'utf8');

function backend() {
    const sources = [];
    const errors = [];
    let failStart = false;
    const context = {
        destination: {},
        createBufferSource() {
            const listeners = new Map();
            const source = {
                started: false,
                stopped: false,
                disconnected: false,
                connect() {},
                disconnect() { this.disconnected = true; },
                addEventListener(name, listener) { listeners.set(name, listener); },
                removeEventListener(name, listener) {
                    if (listeners.get(name) === listener) { listeners.delete(name); }
                },
                start() {
                    if (failStart) { throw new Error('start failed'); }
                    this.started = true;
                },
                stop() {
                    assert.equal(this.started, true);
                    this.stopped = true;
                },
                end() { listeners.get('ended')?.(); },
            };
            sources.push(source);
            return source;
        },
        createGain() {
            return { gain: { value: 0 }, connect() {}, disconnect() {} };
        },
    };
    const sandbox = {
        window: {},
        console: { error(...args) { errors.push(args); } },
        miniquad_add_plugin() {},
    };
    runInNewContext(script, sandbox);
    sandbox.context = context;
    runInNewContext('audio_context = context; sounds.set(1, {}); sounds.set(2, {});', sandbox);
    return { api: sandbox, sources, errors, failStart() { failStart = true; } };
}

test('source stop terminates every overlapping voice but leaves other sounds active', () => {
    const { api, sources, errors } = backend();
    api.audio_play_buffer(1, 0.5, true);
    api.audio_play_buffer(1, 0.5, false);
    api.audio_play_buffer(2, 0.5, true);
    api.audio_source_stop(1);
    assert.deepEqual(sources.map(source => source.stopped), [true, true, false]);
    assert.deepEqual(sources.map(source => source.disconnected), [true, true, false]);
    api.audio_source_stop(1);
    assert.equal(errors.length, 0);
});

test('reusing a stopped playback cannot leave an old looping source running', () => {
    const { api, sources, errors } = backend();
    const first = api.audio_play_buffer(1, 1, true);
    api.audio_playback_stop(first);
    const second = api.audio_play_buffer(1, 1, false);
    assert.equal(sources.length, 2);
    assert.equal(sources[0].stopped, true);
    sources[0].end();
    api.audio_playback_stop(first);
    assert.equal(sources[1].stopped, false);
    api.audio_playback_stop(second);
    assert.equal(sources[1].stopped, true);
    assert.equal(errors.length, 0);
});

test('deleting a sound stops its source before releasing the buffer', () => {
    const { api, sources, errors } = backend();
    api.audio_play_buffer(1, 1, true);
    api.audio_source_delete(1);
    assert.equal(sources[0].stopped, true);
    assert.equal(api.audio_source_is_loaded(1), false);
    assert.equal(api.audio_source_is_loaded(2), true);
    assert.equal(errors.length, 0);
});

test('natural completion recycles the slot without affecting the replacement', () => {
    const { api, sources, errors } = backend();
    api.audio_play_buffer(1, 1, false);
    sources[0].end();
    api.audio_play_buffer(2, 1, false);
    sources[0].end();
    assert.equal(sources.length, 2);
    assert.equal(sources[1].stopped, false);
    assert.equal(errors.length, 0);
});

test('failed starts disconnect and recycle without stopping an unstarted source', () => {
    const harness = backend();
    harness.failStart();
    const playback = harness.api.audio_play_buffer(1, 1, true);
    assert.equal(harness.sources[0].disconnected, true);
    harness.api.audio_playback_stop(playback);
    harness.api.audio_play_buffer(2, 1, false);
    assert.equal(harness.sources.length, 2);
    assert.equal(harness.errors.length, 2);
    assert.equal(harness.sources[0].stopped, false);
});
