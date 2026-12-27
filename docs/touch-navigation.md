# Touch navigation and LAN preview

Use the main world page on a touch device. The same Rust camera handles
both input paths. Drag the left stick to move. Radial travel sets speed
from zero to the selected rate. Drag the canvas to look in any direction.
Hold the arrows for vertical motion and hold ×3 to boost. The minus and
plus controls halve and double travel speed. Tap the rate to restore
automatic speed. The field of view stays fixed during speed changes.

Destinations moves the camera. Details exposes the current scene controls.
View contains visibility, molecular surface settings when applicable and
language. Tap the active tab, the close control or the canvas to dismiss.
The separate laboratory pages keep their existing controls.

The touch layout uses pointer capture per finger. Blur, suspension, resize,
sheet opening and canceled pointers release held input. Touch rendering
caps the world pixel ratio at 1.5. Use the browser's touch emulation to
check portrait widths of 320 and 390 CSS pixels and landscape rotation.
Verify simultaneous stick and look gestures, slow travel, a held boost,
cancellation, pause, panel scrolling, route changes and desktop pointer lock.

## Local network

Run the following from the project root, substituting the host's private
IPv4 address and subnet. The interface option accepts a /24 or narrower
LAN subnet. Omitting it keeps the default loopback behavior.

```powershell
python serve.py --interface 192.168.1.10/24 --port 8766
```

The server exposes the web directory over unencrypted HTTP without login
to clients on that subnet. Use a trusted network and stop it with Ctrl+C
when finished. A separate loopback process may use the same port.
