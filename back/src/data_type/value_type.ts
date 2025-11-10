import { RecordValuesTuple } from 'src/root/tool/type';

export const DATA_VALUE_TYPE_ENUM = {
  PERCENT: 'PERCENT',
  LUX: 'LUX',
  CELSIUS: 'CELSIUS',
} as const;

export type DataValueTypeEnum =
  (typeof DATA_VALUE_TYPE_ENUM)[keyof typeof DATA_VALUE_TYPE_ENUM];

export const DATA_VALUE_TYPE_VALUES: RecordValuesTuple<
  typeof DATA_VALUE_TYPE_ENUM
> = ['PERCENT', 'LUX', 'CELSIUS'];
