# Native Android commands in Metis

`metis-android` lets a native Android Activity call a Rust plugin without loading JavaScript or a WebView. The crate is `no_std` and has no platform dependencies. The Activity manages the user interface, OS permissions and device resources. The plugin handles bounded synchronous decisions that can be tested on the host.

## Activity lifecycle

Compile `java/org/metis/android/MetisBridge.java` into the app. Keep its package, class and native method names unchanged when applying a shrinker. Use one bridge instance per Activity.

1. Load the app's native library with `System.loadLibrary`.
2. In `onResume`, check the required Android permission and pass its current value to `bridge.resume(granted)`. Recheck after permission results if the Activity is still resumed.
3. Use `bridge.invoke(operation, a, b, c, d)` for quick decisions. Define the operation numbers, scalar units and result codes in the application. Keep image buffers, VM references and Android objects on the platform side.
4. Call `bridge.pause()` before releasing devices in `onPause`. Stop outstanding callbacks and check OS permissions at the point of use. The state snapshot cannot cancel a command already running.

## Rust plugin

Export a single `extern "system"` function named `Java_org_metis_android_MetisBridge_dispatch` from the app's `cdylib`. It receives two opaque JNI pointers followed by seven `i32` values for version, state, operation and four arguments. Forward the scalars to the safe library function.

```rust
use metis_android::{Command, UNSUPPORTED, invoke};
fn decide(version: i32, state: i32, operation: i32, args: [i32; 4]) -> i32 {
    invoke(version, state, Command { operation, args }, |cmd| match cmd.operation {
        1 => i32::from(cmd.args[0] >= cmd.args[1]),
        _ => UNSUPPORTED,
    })
}
```

The return value is an `i32`. Reserve `-1` for inactive or unauthorized state and `-2` for an unsupported version or operation. Never unwind across JNI. This first version supports one native dispatcher per app. It has no async queue, permission dialog, persistence, or general Android project generator.

## Build and test

Run `cargo test -p metis-android` for the Rust gate. Exercise the JNI entry on a desktop JVM with pause, denial and unknown-operation cases. Before distributing a build, exercise the actual permission lifecycle and camera or sensor behavior on a device.

For a self-contained `no_std` plugin with no unresolved library dependencies, install the four Rust Android targets with `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android`. Provide a Cargo lockfile and make dependencies available offline. The library name is the Cargo library stem, without `lib` or `.so`.

```powershell
./Build-NativePlugin.ps1 -Manifest path/to/Cargo.toml -Library example -OutputDirectory build
```

The helper uses Rust's LLD linker and stages ARM64, ARMv7, x86-64 and x86 libraries under `build/lib/<abi>`. Package those paths in the APK, then align and sign the APK in the application's build. Plugins requiring Android platform libraries need an NDK toolchain.
