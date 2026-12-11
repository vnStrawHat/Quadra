"""What tools/guibench.py needs of Windows, through ctypes: an app's window, messages posted
to it, what it shows, and what its process has cost. Only the standard library.

Nothing here moves the pointer, types for the user or reads the screen: input is posted to
the app's own window and the picture is asked of the window (specs/14, "The benchmark's
apps on Windows"), so a run does not disturb a desktop in use nor need one that is shown.
"""

import ctypes
import struct
import time
from ctypes import wintypes as w

user32, gdi32, kernel32 = ctypes.windll.user32, ctypes.windll.gdi32, ctypes.windll.kernel32
psapi, winmm = ctypes.windll.psapi, ctypes.windll.winmm
user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))  # per monitor: real pixels
user32.GetDC.restype = w.HDC
user32.ReleaseDC.argtypes = [w.HWND, w.HDC]
user32.PrintWindow.argtypes = [w.HWND, w.HDC, w.UINT]
user32.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
user32.GetClientRect.argtypes = [w.HWND, ctypes.POINTER(w.RECT)]
user32.ClientToScreen.argtypes = [w.HWND, ctypes.POINTER(w.POINT)]
user32.WindowFromPoint.restype = w.HWND
user32.WindowFromPoint.argtypes = [w.POINT]
user32.SetWindowPos.argtypes = [w.HWND, w.HWND, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, w.UINT]
user32.GetWindow.restype = w.HWND
user32.GetWindow.argtypes = [w.HWND, w.UINT]
user32.GetWindowRgn.argtypes = [w.HWND, w.HANDLE]
gdi32.CreateRectRgn.restype = w.HANDLE
gdi32.PtInRegion.argtypes = [w.HANDLE, ctypes.c_int, ctypes.c_int]
user32.MapWindowPoints.argtypes = [w.HWND, w.HWND, ctypes.POINTER(w.POINT), w.UINT]
gdi32.CreateCompatibleDC.restype = w.HDC
gdi32.CreateCompatibleDC.argtypes = [w.HDC]
gdi32.CreateCompatibleBitmap.restype = w.HBITMAP
gdi32.CreateCompatibleBitmap.argtypes = [w.HDC, ctypes.c_int, ctypes.c_int]
gdi32.SelectObject.argtypes = [w.HDC, w.HANDLE]
gdi32.GetDIBits.argtypes = [w.HDC, w.HBITMAP, w.UINT, w.UINT, ctypes.c_void_p, ctypes.c_void_p, w.UINT]
gdi32.DeleteObject.argtypes = [w.HANDLE]
gdi32.DeleteDC.argtypes = [w.HDC]
kernel32.QueryProcessCycleTime.argtypes = [w.HANDLE, ctypes.POINTER(ctypes.c_uint64)]
kernel32.GetCurrentThread.restype = w.HANDLE
kernel32.QueryThreadCycleTime.argtypes = [w.HANDLE, ctypes.POINTER(ctypes.c_uint64)]
psapi.GetProcessMemoryInfo.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD]
kernel32.CreateToolhelp32Snapshot.restype = w.HANDLE
kernel32.Process32FirstW.argtypes = kernel32.Process32NextW.argtypes = [w.HANDLE, ctypes.c_void_p]
kernel32.OpenProcess.restype = w.HANDLE
kernel32.CloseHandle.argtypes = [w.HANDLE]

MOVE, DOWN, UP, WHEEL, KEYDOWN, KEYUP, CHAR = 0x0200, 0x0201, 0x0202, 0x020A, 0x0100, 0x0101, 0x0102
BACKSPACE = 0x08


def refreshes(seconds=1.0):
    """How many times in `seconds` the desktop's compositor let a caller through that waits
    for its next pass (DwmFlush): the display's rate while it is on. The count the compositor
    keeps itself (DWM_TIMING_INFO.cRefresh) moves once a second on this system whatever the
    display does, so it is not read."""
    end, count = time.perf_counter() + seconds, 0
    while time.perf_counter() < end and count < 1000:  # a call that does not wait says nothing
        ctypes.windll.dwmapi.DwmFlush()
        count += 1
    return count


def session():
    """What a cell was measured in: whether the desktop takes input (not locked), the seconds
    since the last input, and the refreshes a second the compositor makes: the display's
    rate while it is on, a few while it is off. What an app paints is paced by them."""
    desktop, name, got = user32.OpenInputDesktop(0, False, 1), ctypes.create_unicode_buffer(64), w.DWORD()
    ok = desktop and user32.GetUserObjectInformationW(desktop, 2, name, 128, ctypes.byref(got))
    last = (w.UINT * 2)(8, 0)
    user32.GetLastInputInfo(ctypes.byref(last))
    return {"desktop": name.value if ok else "locked", "idle_s": (kernel32.GetTickCount() - last[1]) // 1000,
            "refreshes_per_s": refreshes()}


def family(known):
    """Adds to `known` (process id to handle) every process started by one in it that is
    not there yet: a toolkit may do its work in other processes (a web view's), and what
    they cost and hold is the app's. A process that ended stays: its cost counts."""
    snapshot = kernel32.CreateToolhelp32Snapshot(2, 0)  # TH32CS_SNAPPROCESS
    entry = ctypes.create_string_buffer(568)  # PROCESSENTRY32W: its size first
    struct.pack_into("I", entry, 0, 568)
    parents, more = {}, kernel32.Process32FirstW(snapshot, entry)
    while more:
        pid, parent = struct.unpack_from("I", entry, 8)[0], struct.unpack_from("I", entry, 32)[0]
        parents[pid] = parent
        more = kernel32.Process32NextW(snapshot, entry)
    kernel32.CloseHandle(snapshot)
    grew = True
    while grew:
        new = [pid for pid, parent in parents.items() if parent in known and pid not in known]
        for pid in new:
            # ponytail: a process id used again after its first owner ended is taken for a
            # child; compare creation times if a run ever counts a stranger.
            known[pid] = kernel32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        grew = bool(new)
    return known


def shown(pids, wide=0):
    """The shown windows of the processes with a client area of `wide` or wider."""
    found = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, w.HWND, w.LPARAM)
    def each(hwnd, _):
        owner, rect = w.DWORD(), w.RECT()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        user32.GetClientRect(hwnd, ctypes.byref(rect))
        if owner.value in pids and user32.IsWindowVisible(hwnd) and rect.right >= wide:
            found.append(hwnd)
        return True

    user32.EnumWindows(each, 0)
    return found


def window(pids, seconds=30.0):
    """The app's window: the first shown one of its processes with a client area of 1000 or
    wider (a toolkit may show a small helper window first), or None."""
    end, rounds = time.perf_counter() + seconds, 0
    while time.perf_counter() < end:
        found = shown(pids, 1000)
        if found:
            # Above the other windows, not made the active one: an app under another window
            # may draw nothing, and may be sent no wheel (see `covered`).
            user32.SetWindowPos(found[0], w.HWND(-1), 0, 0, 0, 0, 0x13)
            return found[0]
        time.sleep(0.002)
        rounds += 1
        if rounds % 50 == 0:
            family(pids)  # the window may be a later process's
    return None


def covered(hwnd, pids):
    """True when the window on the screen at the middle of the app's is not the app's (a locked
    screen's is over everything): a wheel may go to it, whatever window it was posted to."""
    point, owner = w.POINT(640, 400), w.DWORD()
    user32.ClientToScreen(hwnd, ctypes.byref(point))
    user32.GetWindowThreadProcessId(user32.WindowFromPoint(point), ctypes.byref(owner))
    return owner.value not in pids


def client(hwnd):
    rect = w.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rect))
    return rect.right, rect.bottom


def under(hwnd, x, y):
    """The window a point of the app's window is in, and the point in it: the window itself,
    or the child a toolkit takes its input in, however deep: the topmost child that is shown
    and enabled and has the point in its area, and in its shape where it has one."""
    while True:
        child = user32.GetWindow(hwnd, 5)  # the first child
        while child:
            point, area, shape = w.POINT(x, y), w.RECT(), gdi32.CreateRectRgn(0, 0, 0, 0)
            user32.MapWindowPoints(hwnd, child, ctypes.byref(point), 1)
            user32.GetClientRect(child, ctypes.byref(area))
            inside = (0 <= point.x < area.right and 0 <= point.y < area.bottom
                      and (not user32.GetWindowRgn(child, shape) or gdi32.PtInRegion(shape, point.x, point.y)))
            gdi32.DeleteObject(shape)
            if inside and user32.IsWindowVisible(child) and user32.IsWindowEnabled(child):
                break
            child = user32.GetWindow(child, 2)  # the next one below
        if not child:
            return hwnd, x, y
        hwnd, x, y = child, point.x, point.y


KEYS = {}  # an app's window to the window its keys go to: where its last click went


def post(hwnd, message, wparam=0, x=0, y=0):
    hwnd, x, y = under(hwnd, x, y)
    user32.PostMessageW(hwnd, message, wparam, ((y & 0xFFFF) << 16) | (x & 0xFFFF))


def pointer(hwnd, at):
    """Puts the real pointer over a point of the window: the system then tells the app, as
    for the user's own move. Only for a run that may take the pointer (`--pointer`)."""
    point = w.POINT(*at)
    user32.ClientToScreen(hwnd, ctypes.byref(point))
    user32.SetCursorPos(point.x, point.y)


def arrive(hwnd, at):
    """The pointer comes to a point from the pixel beside it. The system tells a window that
    the pointer left soon after a posted move (the real pointer is elsewhere), and a toolkit
    may not tell its app of a move to where the pointer was last (winit does not): a move
    to the same point again would then leave the app without a pointer."""
    post(hwnd, MOVE, 0, at[0] + 1, at[1])
    post(hwnd, MOVE, 0, *at)


def click(hwnd, at):
    """The pointer comes to a point and the button goes down and up at once."""
    arrive(hwnd, at)
    post(hwnd, DOWN, 1, *at)
    post(hwnd, UP, 0, *at)
    KEYS[hwnd] = under(hwnd, *at)[0]


def key(hwnd, code):
    """A key down and, 30 ms later, up, as a keyboard's arrive. The character is not posted:
    the app's own loop makes it of the key down, and a second one would type twice. The up
    waits because winit (egui, Freya, zgui) looks for the character right behind the down,
    and an up already in the queue stands between them: the key then types nothing."""
    scan, hwnd = user32.MapVirtualKeyW(code, 0), KEYS.get(hwnd, hwnd)
    user32.PostMessageW(hwnd, KEYDOWN, code, 1 | (scan << 16))
    time.sleep(0.03)
    user32.PostMessageW(hwnd, KEYUP, code, 1 | (scan << 16) | (3 << 30))


def wheel(hwnd, delta, at):
    """The wheel turned by `delta` (120 a notch, towards the user when negative) at a point of
    the window: the message carries the point in screen coordinates."""
    arrive(hwnd, at)  # a toolkit may scroll what its last move was over
    point = w.POINT(*at)
    user32.ClientToScreen(hwnd, ctypes.byref(point))
    user32.PostMessageW(under(hwnd, *at)[0], WHEEL, (delta & 0xFFFF) << 16, ((point.y & 0xFFFF) << 16) | (point.x & 0xFFFF))


def picture(hwnd):
    """What the window shows, asked of the window (not read from the screen): the width, the
    height and BGRA rows from the top. A toolkit that presents past the window manager's
    copy gives one flat colour here; `flat` says so."""
    width, height = client(hwnd)
    screen = user32.GetDC(None)
    memory = gdi32.CreateCompatibleDC(screen)
    bitmap = gdi32.CreateCompatibleBitmap(screen, width, height)
    gdi32.SelectObject(memory, bitmap)
    user32.PrintWindow(hwnd, memory, 3)  # the client area, with what the GPU drew
    header = struct.pack("<IiiHHIIiiII", 40, width, -height, 1, 32, 0, 0, 0, 0, 0, 0)
    pixels = ctypes.create_string_buffer(width * height * 4)
    gdi32.GetDIBits(memory, bitmap, 0, height, pixels, header, 0)
    gdi32.DeleteObject(bitmap)
    gdi32.DeleteDC(memory)
    user32.ReleaseDC(None, screen)
    return width, height, pixels.raw


def region(shot, x, y, wide, high):
    width, height, pixels = shot
    rows = range(max(0, y), min(height, y + high))
    return b"".join(pixels[(row * width + x) * 4:(row * width + min(width, x + wide)) * 4] for row in rows)


def same(a, b):
    """True when two looks are equal, or two regions of a picture but for a pixel or two: an
    app may not draw the same picture twice to the last pixel."""
    return a == b or (isinstance(a, bytes) and isinstance(b, bytes) and len(a) == len(b)
                      and (int.from_bytes(a, "little") ^ int.from_bytes(b, "little")).bit_count() <= 64)


def flat(shot):
    """True when a picture is one colour: nothing of the app is in it."""
    return len(set(shot[2][i:i + 4] for i in range(0, len(shot[2]), 4 * 997))) <= 1


def cycles(processes):
    """The processor cycles all the threads of the processes have run."""
    count, total = ctypes.c_uint64(), 0
    for process in processes:
        if kernel32.QueryProcessCycleTime(int(process), ctypes.byref(count)):
            total += count.value
    return total


def memory(processes):
    """The private bytes and the working set of the processes, added up."""
    private = working = 0
    for process in processes:
        counters = (ctypes.c_size_t * 10)()  # PROCESS_MEMORY_COUNTERS_EX: cb and the fault count share the first
        ctypes.cast(counters, ctypes.POINTER(w.DWORD))[0] = ctypes.sizeof(counters)
        if psapi.GetProcessMemoryInfo(int(process), counters, ctypes.sizeof(counters)):
            private, working = private + counters[9], working + counters[2]
    return private, working


def cycles_per_ms():
    """How many cycles a millisecond of a busy thread counts: this thread spins and is read.
    The best of a few rounds, as a round that was interrupted counts fewer."""
    thread, best = kernel32.GetCurrentThread(), 0.0
    for _ in range(5):
        before, start = ctypes.c_uint64(), time.perf_counter()
        kernel32.QueryThreadCycleTime(thread, ctypes.byref(before))
        while time.perf_counter() - start < 0.05:
            pass
        after, took = ctypes.c_uint64(), time.perf_counter() - start
        kernel32.QueryThreadCycleTime(thread, ctypes.byref(after))
        best = max(best, (after.value - before.value) / (took * 1000))
    return best


def fine_clock(on):
    """The system's clock interrupt every millisecond while a run lasts, so that what a
    running thread has cost is known that often."""
    (winmm.timeBeginPeriod if on else winmm.timeEndPeriod)(1)
