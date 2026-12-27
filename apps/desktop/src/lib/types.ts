/** Runs an action, shows what went wrong, and reports whether it worked. */
export type Attempt = (action: () => Promise<unknown>) => Promise<boolean>;
