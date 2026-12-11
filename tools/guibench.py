"""The apps of gui-bench measured from outside on Windows (specs/14, "The benchmark's apps on
Windows"): python tools/guibench.py out.jsonl name=app.exe [name=app.exe ..] [--quick]

Each app is started as the benchmark starts it (`--scenario app|list --rows N`), driven at the
benchmark's points by messages posted to its window, and measured as a process: what an
interaction costs its processor until it is quiet again, its startup, its memory, its idle.
A line of JSON a measurement. `--quick` takes the smallest size only, to try a setup;
`--pointer` lets the run put the real pointer over the window, which the hover probes need;
`--rows=N` takes the app at that size alone.
"""

import json
import os
import subprocess
import sys
import time

import guibench_win as win

APP_ROWS, LIST_ROWS = (30, 300, 1000, 3000), (10_000, 1_000_000)
PARK, SEARCH, LIVE, SCROLL_AT = (500, 32), (816, 32), (996, 32), (760, 720)
# Seconds at rest that end a response. Longer than the system takes to tell a window that
# the pointer is not over it (some 100 ms after a posted move): that leave, and the frame it
# costs, is then in every sample alike and not in the next one.
QUIET = 0.15
# At rest: no more work in those seconds than twice what the app does idle (an app may wake
# every refresh for nothing; `rest` measures it) and this many ms. Before the idle is known,
# REST ms a second stand for it.
FLOOR, REST = 0.05, 3.0
LIMIT = 5.0  # seconds after which a response that never rests is given up: counted in `capped`
# Seconds a response is given before its rest is looked for, where the compositor is slow
# (under 30 refreshes a second: the display is off). An app's frames then come up to a
# second or two after the input, in pieces with rests between them, and a rest of 150 ms
# ends a sample before its work, which the next sample is then charged. 0: not waited.
WINDOW = 0.0
POINTER = False
ROW, ROWS_TOP = 52, 596


def nav(i):
    return (120, 80 + 44 * i + 20)


def orders(first):
    top = ROWS_TOP + first * ROW
    return (264, top, 992, 800 - top)


class App:
    def __init__(self, name, exe, scenario, rows, out):
        self.name, self.scenario, self.rows, self.out = name, scenario, rows, out
        self.idle, self.capped = REST, 0  # ms a second at rest; responses that never rested
        start = time.perf_counter()
        # The flags as the benchmark gives them, and as the environment its launcher of a
        # packaged app turns them into (an app without a command line reads these).
        env = dict(os.environ, GUI_BENCH_SCENARIO=scenario, GUI_BENCH_ROWS=str(rows))
        self.process = subprocess.Popen([exe, "--scenario", scenario, "--rows", str(rows)], env=env,
                                        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        # The app is its process and those it starts: their cost and their memory are its.
        self.family = {self.process.pid: self.process._handle}
        self.hwnd = win.window(self.family)
        if not self.hwnd:
            self.close()
            raise RuntimeError(f"{name}: no window")
        shown = time.perf_counter() - start
        ready = self.until_quiet(start, quiet=0.3, limit=20.0, grows=True)
        private, working = win.memory(win.family(self.family).values())
        # The window is told it is the active one, as a window that was clicked is.
        win.user32.PostMessageW(self.hwnd, 0x0006, 1, 0)  # WM_ACTIVATE
        win.user32.PostMessageW(self.hwnd, 0x0007, 0, 0)  # WM_SETFOCUS
        win.post(self.hwnd, win.MOVE, 0, *PARK)
        self.until_quiet(time.perf_counter(), quiet=0.3)
        # `ready_ms` is None for an app that never rested in 20 s.
        self.say("startup", window_ms=shown * 1e3, ready_ms=ready, cpu_ms=self.cycles() / HZ,
                 private_mb=private / 2**20, working_mb=working / 2**20, processes=len(self.family),
                 binary_mb=os.path.getsize(exe) / 2**20,
                 flat=win.flat(win.picture(self.hwnd)))

    def cycles(self):
        return win.cycles(self.family.values())

    def close(self):
        # The whole of it: a process the app started may outlive it.
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(self.process.pid)], capture_output=True)
        self.process.wait()

    def say(self, probe, **values):
        line = {"app": self.name, "scenario": self.scenario, "rows": self.rows, "probe": probe, **values}
        self.out.write(json.dumps(line) + "\n")
        self.out.flush()

    def until_quiet(self, start, quiet=QUIET, limit=LIMIT, grows=False):
        """Waits until the app has been at rest for `quiet` seconds. Returns the ms from
        `start` to the beginning of that rest, or None when it never rested in `limit`.
        `grows`: the app is coming up, and the processes it starts are looked for meanwhile."""
        allowed, rounds = (2 * self.idle * quiet + FLOOR) * HZ, 0
        seen = [(time.perf_counter(), self.cycles())]  # readings of the last `quiet`
        while True:
            time.sleep(0.0005)
            rounds += 1
            if grows and rounds % 50 == 1:
                win.family(self.family)
            now, count = time.perf_counter(), self.cycles()
            seen.append((now, count))
            while now - seen[1][0] >= quiet:
                seen.pop(0)
            if now - seen[0][0] >= quiet and count - seen[0][1] <= allowed:
                return (seen[0][0] - start) * 1e3
            if now - start > limit:
                self.capped += 1
                return None

    def rest(self, seconds=5):
        """The idle: the processor an app at rest uses, in ms a second. The median of some
        seconds: an app of several processes is still starting some of them in the first."""
        win.family(self.family)  # whatever it started while it came up
        marks = [self.cycles()] + [time.sleep(1.0) or self.cycles() for _ in range(seconds)]
        self.idle = sorted(b - a for a, b in zip(marks, marks[1:]))[seconds // 2] / HZ
        self.say("idle", cpu_ms_per_s=self.idle)

    def cost(self, act, held=0.0):
        """What `act` costs the process: the processor ms it used until it was at rest again
        (after WINDOW seconds, where the compositor is slow), less what it uses idle in
        that time. `held`: the seconds it is given instead, where what it opens keeps the
        app from resting."""
        start = time.perf_counter()
        before = self.cycles()
        act()
        time.sleep(max(WINDOW, held))
        held or self.until_quiet(start, limit=WINDOW + LIMIT)
        idle = self.idle * (time.perf_counter() - start) if WINDOW else 0.0
        return max(0.0, (self.cycles() - before) / HZ - idle)

    def do(self, act):
        """An input that is not measured, and the app at rest again after it."""
        act()
        time.sleep(WINDOW / 4)
        self.until_quiet(time.perf_counter())

    def probe(self, name, act, undo, roi, count, look=None, held=0.0):
        """`count` samples of `act` (a third of them where the compositor is slow: a sample
        is long there); `undo` brings the state back between them, and is a sample too
        when it is the same input (a toggle's two ways). Its own costs are `undo_ms`."""
        capped, count = self.capped, count // 3 if WINDOW else count
        win.family(self.family)
        # What is looked at: the region of the window's picture, None when the picture cannot
        # be had (see `picture`: the numbers are then not verified), or what `look` gives.
        look = look or (lambda: (lambda shot: None if win.flat(shot) else win.region(shot, *roi))(win.picture(self.hwnd)))
        before = look()
        self.cost(act, held)
        after = look()
        self.cost(undo)
        back = look()
        if self.capped - capped == 2:
            # An app that does not come to rest has no cost of a response to read.
            return self.say(name, seen=None, capped=2, cpu_ms=[])
        # Seen: the response shows and the state came back.
        seen = None if before is None else (not win.same(before, after) and win.same(before, back))
        cpu, back = [], []
        while len(cpu) < count:
            cpu.append(self.cost(act, held))
            (cpu if undo is act else back).append(self.cost(undo))
        self.say(name, seen=seen, capped=self.capped - capped, cpu_ms=[round(v, 3) for v in cpu],
                 undo_ms=[round(v, 3) for v in back])

    def hover(self, name, at, away, roi):
        if not POINTER:
            return  # a posted move is no hover while the real pointer is elsewhere
        move = lambda to: (lambda: win.pointer(self.hwnd, to))
        self.cost(move(away))
        self.probe(name, move(at), move(away), roi, 30)
        self.cost(move(PARK))

    def toggle(self, name, at, roi, undo=None):
        act = lambda: win.click(self.hwnd, at)
        self.probe(name, act, act if undo is None else (lambda: win.click(self.hwnd, undo)), roi, 18)
        self.do(lambda: win.post(self.hwnd, win.MOVE, 0, *PARK))

    def menu(self, at, roi):
        """The menu. Where the click opens it in a window of its own, the response is that
        window (the main window's picture does not change), it is open for half a second
        and Escape closes it, as in the benchmark's probe of such a menu."""
        windows = lambda: len(win.shown(self.family))
        click, escape, before = (lambda: win.click(self.hwnd, at)), (lambda: win.key(self.hwnd, 0x1B)), windows()
        self.cost(click)
        own = windows() > before
        self.cost(escape if own else click)
        if not own:
            return self.toggle("click-menu", at, roi)
        self.probe("click-menu", click, escape, roi, 18, look=windows, held=0.5)
        self.do(lambda: win.post(self.hwnd, win.MOVE, 0, *PARK))

    def typed(self, name, letter, roi):
        self.do(lambda: win.click(self.hwnd, SEARCH))
        act = lambda: win.key(self.hwnd, ord(letter.upper()))
        self.probe(name, act, lambda: win.key(self.hwnd, win.BACKSPACE), roi, 18)
        self.do(lambda: win.post(self.hwnd, win.MOVE, 0, *PARK))

    def paced(self, name, seconds, each=None):
        """A second or two at 144 refreshes a second, `each` run every refresh: the processor
        the app used, in ms a second. With an input, what the app does after the last of
        them is counted too, until it rests, less its idle."""
        before, start = self.cycles(), time.perf_counter()
        for refresh in range(int(seconds * 144)):
            if each:
                each()
            while time.perf_counter() - start < (refresh + 1) / 144:
                pass
        after = 0.0
        if each:
            time.sleep(WINDOW)
            self.until_quiet(time.perf_counter())
            after = self.idle * (time.perf_counter() - start - seconds)
        self.say(name, cpu_ms_per_s=((self.cycles() - before) / HZ - after) / seconds)

    def scroll(self):
        """The wheel at 9.6 notches a second for a second, a message a refresh, then back:
        about the benchmark's glide where a notch is 100 px. How far a notch scrolls is the
        toolkit's own."""
        if self.rows * ROW < 800 + 800 * 1.5:
            return
        self.do(lambda: win.post(self.hwnd, win.MOVE, 0, *SCROLL_AT))
        for round_ in range(4):  # one to warm up
            self.paced("scroll" if round_ else "scroll-warm", 1.0,
                       lambda: win.wheel(self.hwnd, -8, SCROLL_AT))
            self.do(lambda: win.wheel(self.hwnd, 120 * 40, SCROLL_AT))
        self.do(lambda: win.post(self.hwnd, win.MOVE, 0, *PARK))


def run_app(app):
    row = lambda r: ROWS_TOP + r * ROW
    app.hover("hover-nav", nav(3), nav(5), (12, 80 + 44 * 3, 216, 40))
    app.hover("hover-row", (760, row(1) + 26), (760, row(3) + 26), (264, row(1), 992, ROW))
    app.toggle("click-compare", (1216, 426), (284, 288, 600, 228))
    app.toggle("click-filter", (949, 384), orders(1))
    app.toggle("click-sort", (264 + 848 + 90, 574), orders(0))
    app.menu((1148, 32), (1100, 54, 160, 126))
    app.typed("key-search", "z", orders(0))
    app.scroll()
    # No waiting for quiet while the spinner turns: the app does not rest.
    win.click(app.hwnd, LIVE)
    time.sleep(0.5)
    for _ in range(3):
        app.paced("live", 2.0)
    # An app busy with its frames may take the click's move, and the leave the system sends
    # after it (the real pointer is elsewhere), before the press arrives: a toolkit that
    # places a press by the last move then loses the click. Again until the app rests.
    for _ in range(5):
        win.click(app.hwnd, LIVE)
        if app.until_quiet(time.perf_counter(), limit=2.0) is not None:
            break
    content = (240, 64, 1040, 736)
    app.toggle("page-messages", nav(6), content, undo=nav(0))
    app.do(lambda: win.click(app.hwnd, nav(6)))
    app.toggle("page-overview", nav(0), content, undo=nav(6))
    app.typed("key-type", "a", (676, 14, 280, 36))


def run_list(app):
    row = lambda r: 44 + r * ROW
    app.hover("hover-row", (760, row(1) + 26), (760, row(3) + 26), (0, row(1), 1280, ROW))
    app.toggle("click-sort", (1280 - 24 - 30, 22), (0, 44, 1280, 756))
    app.scroll()


def main(args):
    global POINTER, WINDOW
    quick, POINTER = "--quick" in args, "--pointer" in args
    only = [int(a[7:]) for a in args if a.startswith("--rows=")]
    args = [a for a in args if not a.startswith("--")]
    out = open(args[0], "a", encoding="utf-8")
    win.fine_clock(True)
    for spec in args[1:]:
        name, exe = spec.split("=", 1)
        cells = [("app", n) for n in only or APP_ROWS] + [("list", n) for n in ([] if only else LIST_ROWS)]
        for scenario, rows in cells[:1] if quick else cells:
            session = win.session()
            paced = 30 <= session["refreshes_per_s"] < 1000  # 1000: the wait did not wait
            WINDOW = 0.0 if paced else 2.0
            print(f"{name} {scenario} {rows}: {session}", file=sys.stderr, flush=True)
            try:
                app = App(name, os.path.abspath(exe), scenario, rows, out)
                app.say("session", window_s=WINDOW, covered=win.covered(app.hwnd, app.family), **session)
            except RuntimeError as error:
                print(error, file=sys.stderr)
                continue
            try:
                app.rest()
                (run_app if scenario == "app" else run_list)(app)
            except Exception as error:  # a cell that fails is not the run's end
                print(f"{name} {scenario} {rows}: {error!r}", file=sys.stderr)
            finally:
                app.say("end", alive=app.process.poll() is None)  # an app that died rests, at no cost
                app.close()
    win.fine_clock(False)


if __name__ == "__main__":
    HZ = win.cycles_per_ms()
    main(sys.argv[1:])
