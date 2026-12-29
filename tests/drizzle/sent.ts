/** The statements that went to the driver. */
export const sent: string[] = [];

/** Everything but what starts and ends a transaction. */
export function record(sql: string) {
  if (!/^(begin|commit|rollback)\b/i.test(sql)) {
    // One line is one statement.
    sent.push(sql.trim().replace(/\s*\n\s*/g, ' '));
  }
}
