# Rules for tests

If a check covers several fields, test each field with its own case, for everything that the check looks at: that the field is missing, that it has the wrong data type, and so on. One example isn't enough: if only a missing `commit` is tested, nobody notices when `file` is no longer required, or when it can be a number.

Every function needs tests, for the happy path (right input gives the right result) and for the negative paths (wrong input is refused, with the right message).
