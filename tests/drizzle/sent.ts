/** The statements that went to the driver. */
export const sent: string[] = [];

let fails = false;

/** The next statement reaches the database, which refuses it. */
export function failNext() {
  fails = true;
}

/** Everything but what starts and ends a transaction. */
export function record(sql: string) {
  if (!/^(begin|commit|rollback)\b/i.test(sql)) {
    // One line is one statement.
    sent.push(sql.trim().replace(/\s*\n\s*/g, ' '));
    if (fails) {
      fails = false;
      throw new Error('refused');
    }
  }
}
