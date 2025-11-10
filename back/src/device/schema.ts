import { createInsertSchema, createSelectSchema } from 'drizzle-zod';
import { DataType, GetDataTypeResult } from 'src/data_type/schema';
import { devices } from 'src/root/database/schema';
import { atLeastOneFieldDefined } from 'src/root/tool/zod';
import { z } from 'zod';
import {
  DeviceSensorData,
  GetDeviceSensorDataResult,
} from './sensor_data/schema';
import { DeviceDraft } from './draft/schema';

export const Device = createSelectSchema(devices);

export type Device = z.infer<typeof Device>;

export const DevicePartial = Device.pick({
  uuid: true,
});

export type DevicePartial = z.infer<typeof DevicePartial>;

export const UpdatedDevice = Device.partial();

export type UpdatedDevice = z.infer<typeof UpdatedDevice>;

export const DeviceWithSensorData = Device.extend({
  data: z.array(
    DataType.extend({
      deviceSensorData: z.array(DeviceSensorData),
    }),
  ),
});

export type DeviceWithSensorData = z.infer<typeof DeviceWithSensorData>;

export const NewDevice = createInsertSchema(devices).extend({
  uuid: createInsertSchema(devices).shape.uuid.unwrap(),
});

export type NewDevice = z.infer<typeof NewDevice>;

export const GetDeviceResult = Device.pick({
  uuid: true,
  name: true,
  isActivate: true,
  lastTriggering: true,
});

export type GetDeviceResult = z.infer<typeof GetDeviceResult>;

export const GetDeviceWithSensorDataResult = GetDeviceResult.extend({
  data: z.array(
    GetDataTypeResult.extend({
      deviceSensorData: z.array(GetDeviceSensorDataResult),
    }),
  ),
});

export type GetDeviceWithSensorDataResult = z.infer<
  typeof GetDeviceWithSensorDataResult
>;

export const GetDevicesResult = z.object({
  devices: z.array(GetDeviceResult),
});

export type GetDevicesResult = z.infer<typeof GetDevicesResult>;

export const DeviceRegisteringInput = Device.pick({
  name: true,
}).merge(DeviceDraft.pick({ code: true }));

export type DeviceRegisteringInput = z.infer<typeof DeviceRegisteringInput>;

export const UpdatedDeviceInput = Device.pick({
  name: true,
  isActivate: true,
})
  .partial()
  .refine(atLeastOneFieldDefined, {
    message:
      'At least one field within these fields "name" and "isActivate" must be defined',
  });

export type UpdatedDeviceInput = z.infer<typeof UpdatedDeviceInput>;

export const DeviceRegisteringResult = z.object({
  token: z.string(),
});

export type DeviceRegisteringResult = z.infer<typeof DeviceRegisteringResult>;
