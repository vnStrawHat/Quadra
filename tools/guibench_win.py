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


def window(pid, seconds=30.0):
    """The app's window: the first shown one of the process with a client area of 1000 or
    wider (a toolkit may show a small helper window first), or None."""
    found = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, w.HWND, w.LPARAM)
    def each(hwnd, _):
        owner, rect = w.DWORD(), w.RECT()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        user32.GetClientRect(hwnd, ctypes.byref(rect))
        if owner.value == pid and user32.IsWindowVisible(hwnd) and rect.right >= 1000:
            found.append(hwnd)
        return True

    end = time.perf_counter() + seconds
    while not found and time.perf_counter() < end:
        user32.EnumWindows(each, 0)
        if not found:
            time.sleep(0.002)
    return found[0] if found else None


def client(hwnd):
    rect = w.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rect))
    return rect.right, rect.bottom


def post(hwnd, message, wparam=0, x=0, y=0):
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


def key(hwnd, code):
    """A key down and, 30 ms later, up, as a keyboard's arrive. The character is not posted:
    the app's own loop makes it of the key down, and a second one would type twice. The up
    waits because winit (egui, Freya, zgui) looks for the character right behind the down,
    and an up already in the queue stands between them: the key then types nothing."""
    scan = user32.MapVirtualKeyW(code, 0)
    user32.PostMessageW(hwnd, KEYDOWN, code, 1 | (scan << 16))
    time.sleep(0.03)
    user32.PostMessageW(hwnd, KEYUP, code, 1 | (scan << 16) | (3 << 30))


def wheel(hwnd, delta, at):
    """The wheel turned by `delta` (120 a notch, towards the user when negative) at a point of
    the window: the message carries the point in screen coordinates."""
    arrive(hwnd, at)  # a toolkit may scroll what its last move was over
    point = w.POINT(*at)
    user32.ClientToScreen(hwnd, ctypes.byref(point))
    user32.PostMessageW(hwnd, WHEEL, (delta & 0xFFFF) << 16, ((point.y & 0xFFFF) << 16) | (point.x & 0xFFFF))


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


def flat(shot):
    """True when a picture is one colour: nothing of the app is in it."""
    return len(set(shot[2][i:i + 4] for i in range(0, len(shot[2]), 4 * 997))) <= 1


def cycles(process):
    """The processor cycles all the threads of a process have run."""
    count = ctypes.c_uint64()
    kernel32.QueryProcessCycleTime(int(process), ctypes.byref(count))
    return count.value


def memory(process):
    """The private bytes and the working set of a process."""
    counters = (ctypes.c_size_t * 10)()  # PROCESS_MEMORY_COUNTERS_EX: cb and the fault count share the first
    ctypes.cast(counters, ctypes.POINTER(w.DWORD))[0] = ctypes.sizeof(counters)
    psapi.GetProcessMemoryInfo(int(process), counters, ctypes.sizeof(counters))
    return counters[9], counters[2]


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
