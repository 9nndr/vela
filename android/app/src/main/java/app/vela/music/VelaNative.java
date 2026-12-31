package app.vela.music;

/**
 * Thin bridge to the native Rust engine (`libvela_core.so`, built from `crates/vela-ffi`).
 * Every call dispatches structured JSON commands directly into Rust.
 */
public final class VelaNative {
    private static final boolean LOADED;

    static {
        boolean ok = false;
        try {
            System.loadLibrary("vela_core");
            ok = true;
        } catch (UnsatisfiedLinkError ignored) {
            ok = false;
        }
        LOADED = ok;
    }

    public static boolean isLoaded() {
        return LOADED;
    }

    public static native String dispatchJson(String requestJson);

    private VelaNative() {}
}
