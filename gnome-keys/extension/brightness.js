// The brightness the lower panel gets from the upper panel. No GNOME imports
// here, so that it can be tested with plain data (brightness.test.js).

/** Whether a backlight is a number with a range of one value or more. */
function valid(backlight) {
    return (
        Number.isFinite(backlight?.value) &&
        Number.isFinite(backlight.min) &&
        Number.isFinite(backlight.max) &&
        backlight.min <= backlight.max
    );
}

/**
 * The brightness to set on the lower panel, or null when nothing is to be set.
 * `upper` and `lower` are {value, min, max}, or null for a panel or a
 * backlight that is not there. The value of the upper panel keeps its place in
 * its range, rounded and held inside the range of the lower panel.
 */
export function lowerBrightness(upper, lower) {
    if (!valid(upper) || !valid(lower)) return null;

    const span = upper.max - upper.min;
    const share = span === 0 ? 0 : (upper.value - upper.min) / span;
    const scaled = Math.round(lower.min + share * (lower.max - lower.min));
    const target = Math.min(lower.max, Math.max(lower.min, scaled));

    return target === lower.value ? null : target;
}

/** {value, min, max} of a MetaBacklight; null if there is none. */
function rangeOf(backlight) {
    if (!backlight) return null;
    return {
        value: backlight.brightness,
        min: backlight.brightness_min,
        max: backlight.brightness_max,
    };
}

/** The backlight of the monitor with this connector; null if there is none. */
function backlightOf(monitors, connector) {
    const monitor = monitors.find((m) => m.get_connector() === connector);

    return monitor?.get_backlight?.() ?? null;
}

/**
 * What to do with the two panels now, from the MetaMonitorManager `manager`:
 * `watch` lists the backlights whose `notify::brightness` is to be followed,
 * and `set` is null or {backlight, value}, the lower backlight and its new
 * value. The lower panel is followed too, so that a change of it alone is set
 * back. This ends if GNOME Shell keeps the value that it is given: a set that
 * does not change the value is not made. Not verified on the hardware.
 */
export function plan(manager, upperConnector, lowerConnector) {
    const monitors = manager.get_monitors();
    const upper = backlightOf(monitors, upperConnector);
    const lower = backlightOf(monitors, lowerConnector);

    if (!upper) return {watch: [], set: null};

    const value = lowerBrightness(rangeOf(upper), rangeOf(lower));

    return {
        watch: lower ? [upper, lower] : [upper],
        set: value === null ? null : {backlight: lower, value},
    };
}
