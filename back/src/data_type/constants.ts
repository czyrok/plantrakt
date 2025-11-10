import { NewDataType } from './schema';
import { DataTypeEnum } from './type';

export const DEFAULT_DATA_TYPES: {
  [Type in DataTypeEnum]: NewDataType & { type: Type };
} = {
  TEMPERATURE: {
    uuid: 'b72a8a85-f37e-478b-862c-122a91e99533',
    type: 'TEMPERATURE',
    valueType: 'CELSIUS',
    valueMin: -5,
    valueMax: 100,
  },
  GROUND_HUMIDITY: {
    uuid: 'b9dc2b6f-4f12-4efb-8159-aa1ba8b98425',
    type: 'GROUND_HUMIDITY',
    valueType: 'PERCENT',
    valueMin: 0,
    valueMax: 100,
  },
  LUMINOSITY: {
    uuid: 'aa604013-9689-424f-8b4f-aa87832d7402',
    type: 'LUMINOSITY',
    valueType: 'LUX',
    valueMin: 0,
    valueMax: 500,
  },
  WATER_LEVEL: {
    uuid: 'e6a99b56-cbe8-46de-95b2-4a22b187fccb',
    type: 'WATER_LEVEL',
    valueType: 'PERCENT',
    valueMin: 0,
    valueMax: 100,
  },
};
