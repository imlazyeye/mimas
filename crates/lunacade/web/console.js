// The console on the page: a canvas the machine's screen is copied into, the keyboard and mouse
// passed on to it, and a loop that tells it how much time has passed.

import { button, h } from './dom.js';

const WIDTH = 256;
const HEIGHT = 144;

// how far back the frame time reported in `stats` averages
const AVERAGE_OVER = 5000;

// `hooks` gets `loaded()` when a cart has taken over, before its first output, `print(line)`,
// `fault(diagnostic)`, `stats({fps, ms, state})` twice a second and `crash(error)` when the wasm
// throws, after which nothing runs until the next `load`. An editor can also read `changed`
// after frames run, map keyboard shortcuts and clamp captured drags to the screen.
export function mountConsole(frame, hooks, options = {}) {
    const canvas = h('canvas', {
        width: WIDTH,
        height: HEIGHT,
        tabindex: 0,
        'aria-label': options.label ?? 'The console. Click it so it has the keyboard.',
    });
    frame.prepend(canvas);
    const context = canvas.getContext('2d');
    const image = context.createImageData(WIDTH, HEIGHT);
    const rgba = new Uint8Array(image.data.buffer);

    let console = null;
    let paused = false;
    let halted = false;
    let last = 0;
    let ran = 0;
    // every frame of the last `AVERAGE_OVER` as `[when it ended, how long it took]`
    let recent = [];
    let tick = 0;

    // Move the live frame into a page modal, keeping the same canvas, machine and input
    // listeners. ResizeObserver fits it again when it opens and when it returns home.
    const title = options.title ?? 'Game';
    const home = h('div', { class: 'screen-slot' });
    const dialog = h('dialog', { class: 'screen-dialog', 'aria-label': `Expanded ${title.toLowerCase()}` });
    const expand = button('Expand', () => {
        releaseInput();
        console?.mouse(-1, -1);
        dialog.append(frame);
        if (options.notice) dialog.append(options.notice);
        document.documentElement.classList.add('screen-expanded');
        dialog.showModal();
        canvas.focus({ preventScroll: true });
    }, { 'aria-label': `Expand ${title.toLowerCase()}`, 'aria-haspopup': 'dialog' });
    const close = button('Close (Esc)', () => dialog.close());
    dialog.append(h('div', { class: 'screen-dialog-head' }, h('strong', {}, title), close));
    document.body.append(dialog);
    frame.before(h('div', { class: 'screen-tools' }, expand), home);
    home.append(frame);
    dialog.addEventListener('close', () => {
        releaseInput();
        console?.mouse(-1, -1);
        home.append(frame);
        if (options.notice) home.after(options.notice);
        document.documentElement.classList.remove('screen-expanded');
        expand.focus({ preventScroll: true });
    });

    // the screen keeps a whole number of device pixels for each of its own, in the middle of the
    // frame
    new ResizeObserver(() => {
        const dpr = window.devicePixelRatio || 1;
        const fit = Math.min((frame.clientWidth * dpr) / WIDTH, (frame.clientHeight * dpr) / HEIGHT);
        const scale = Math.max(1, Math.floor(fit)) / dpr;
        canvas.style.width = `${WIDTH * scale}px`;
        canvas.style.height = `${HEIGHT * scale}px`;
    }).observe(frame);

    function key(event, down) {
        const shortcut = down ? options.shortcut?.(event) : undefined;
        if (shortcut !== undefined) {
            console?.press(shortcut);
            event.preventDefault();
            return;
        }
        if (console?.key(event.code, down)) event.preventDefault();
    }
    canvas.addEventListener('keydown', (event) => key(event, true));
    canvas.addEventListener('keyup', (event) => key(event, false));
    function releaseInput() {
        console?.release();
    }
    canvas.addEventListener('blur', releaseInput);
    window.addEventListener('blur', releaseInput);
    function moveMouse(event) {
        const rect = canvas.getBoundingClientRect();
        const x = Math.floor(((event.clientX - rect.left) / rect.width) * WIDTH);
        const y = Math.floor(((event.clientY - rect.top) / rect.height) * HEIGHT);
        if (options.clampDrag && canvas.hasPointerCapture(event.pointerId)) {
            console?.mouse(Math.max(0, Math.min(WIDTH - 1, x)), Math.max(0, Math.min(HEIGHT - 1, y)));
        } else {
            console?.mouse(x, y);
        }
    }
    canvas.addEventListener('pointermove', moveMouse);
    canvas.addEventListener('pointerleave', (event) => {
        if (!canvas.hasPointerCapture(event.pointerId)) console?.mouse(-1, -1);
    });
    canvas.addEventListener('pointerdown', (event) => {
        if (event.button !== 0 && event.button !== 2) return;
        canvas.setPointerCapture(event.pointerId);
        moveMouse(event);
        console?.mouse_button(event.button === 2, true);
        canvas.focus({ preventScroll: true });
        event.preventDefault();
    });
    canvas.addEventListener('pointerup', moveMouse);
    canvas.addEventListener('pointercancel', releaseInput);
    canvas.addEventListener('lostpointercapture', () => {
        console?.mouse_button(false, false);
        console?.mouse_button(true, false);
    });
    window.addEventListener('pointerup', (event) => {
        if (event.button === 0 || event.button === 2) console?.mouse_button(event.button === 2, false);
    });
    canvas.addEventListener('contextmenu', (event) => event.preventDefault());

    function state() {
        if (!console) return 'idle';
        if (halted) return 'halted';
        return paused ? 'paused' : 'running';
    }

    function show() {
        console.screen(rgba);
        context.putImageData(image, 0, 0);
    }

    function report() {
        for (const line of console.take_output()) hooks.print(line);
        const fault = console.fault();
        if (fault) {
            halted = true;
            hooks.fault(JSON.parse(fault));
        }
        hooks.changed?.(console);
    }

    function crash(error) {
        console = null;
        hooks.crash(error);
    }

    function loop(now) {
        requestAnimationFrame(loop);
        const passed = now - last;
        last = now;
        if (now - tick >= 500) {
            tick = now;
            recent = recent.filter(([at]) => now - at < AVERAGE_OVER);
            const total = recent.reduce((sum, [, took]) => sum + took, 0);
            const ms = recent.length ? total / recent.length : null;
            hooks.stats({ fps: ran * 2, ms, state: state() });
            ran = 0;
        }
        if (!console || paused || halted) return;
        const start = performance.now();
        try {
            const frames = console.advance(passed);
            const end = performance.now();
            for (let i = 0; i < frames; i += 1) recent.push([end, (end - start) / frames]);
            ran += frames;
            report();
            if (frames) show();
        } catch (error) {
            crash(error);
        }
    }
    requestAnimationFrame(loop);

    return {
        // creates a console, and gives back the diagnostics of
        // one that doesn't load (the one that was running keeps running then)
        load(create) {
            let next;
            try {
                next = create();
            } catch (error) {
                if (typeof error !== 'string') throw error;
                return JSON.parse(error);
            }
            console?.free();
            console = next;
            halted = false;
            paused = false;
            recent = [];
            hooks.loaded();
            try {
                show();
                report();
            } catch (error) {
                crash(error);
            }
            return null;
        },
        stop() {
            console?.free();
            console = null;
        },
        get paused() {
            return paused;
        },
        set paused(value) {
            if (value) releaseInput();
            paused = value;
        },
        get state() {
            return state();
        },
        focus() {
            canvas.focus({ preventScroll: true });
        },
    };
}
