import { RecordValuesTuple } from 'src/root/tool/type';

export const DATA_TYPE_ENUM = {
  TEMPERATURE: 'TEMPERATURE',
  GROUND_HUMIDITY: 'GROUND_HUMIDITY',
  LUMINOSITY: 'LUMINOSITY',
  WATER_LEVEL: 'WATER_LEVEL',
} as const;

export type DataTypeEnum = (typeof DATA_TYPE_ENUM)[keyof typeof DATA_TYPE_ENUM];

export const DATA_TYPE_VALUES: RecordValuesTuple<typeof DATA_TYPE_ENUM> = [
  'TEMPERATURE',
  'GROUND_HUMIDITY',
  'LUMINOSITY',
  'WATER_LEVEL',
];
