import ctypes
import time

x = ctypes.CDLL("libX11.so.6")
c = ctypes.CDLL("libXcursor.so.1")
x.XOpenDisplay.restype = ctypes.c_void_p
c.XcursorLibraryLoadCursor.restype = ctypes.c_ulong
x.XDefaultRootWindow.restype = ctypes.c_ulong
display = ctypes.c_void_p(x.XOpenDisplay(None))
root = x.XDefaultRootWindow(display)
arrow = c.XcursorLibraryLoadCursor(display, b"left_ptr")
found_root, parent = ctypes.c_ulong(), ctypes.c_ulong()
children, count = ctypes.POINTER(ctypes.c_ulong)(), ctypes.c_uint()
x.XQueryTree(display, ctypes.c_ulong(root), ctypes.byref(found_root), ctypes.byref(parent), ctypes.byref(children), ctypes.byref(count))
for window in [root] + [children[i] for i in range(count.value)]:
    x.XDefineCursor(display, ctypes.c_ulong(window), ctypes.c_ulong(arrow))
x.XSync(display, 0)
time.sleep(90)
