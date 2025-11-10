export const atLeastOneFieldDefined = (
  record: Record<string | number | symbol, unknown>,
) => Object.values(record).some((value) => value !== undefined);
