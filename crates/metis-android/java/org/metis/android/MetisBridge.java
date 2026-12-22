package org.metis.android;

/** One instance per Activity. Call resume after checking permission, pause before closing devices.
 * The native plugin is loaded by the application. The bridge retains no Activity or camera objects.
 */
public final class MetisBridge {
    private volatile int state;
    public void resume(boolean granted) { state = granted ? 3 : 1; }
    public void pause() { state = 0; }

    public int invoke(int operation, int a, int b, int c, int d) {
        return dispatch(1, state, operation, a, b, c, d);
    }
    private static native int dispatch(int version, int state, int operation,
                                       int a, int b, int c, int d);
}
