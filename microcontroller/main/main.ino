#include <Wire.h>
#include <WiFi.h>
#include <WiFiManager.h>
#include <ChainableLED.h>
#include <ArduinoWebsockets.h>
#include <ArduinoJson.h>
#include <Grove_Temperature_And_Humidity_Sensor.h>

#include <cstdlib>

#include "FeatherShieldPinouts.h"

using namespace websockets;

/* -------------------------------------------- */

#define WIFI_PORTAL_NAME "Plantrakt"
#define WIFI_PORTAL_PASSWORD "checkmyplant"

WiFiManager wifiPortal;
WiFiManagerParameter apiServerHostParameter("api_server_host", "API server host", "192.168.43.155", 15);
WiFiManagerParameter apiServerPortParameter("api_server_port", "API server port", "3000", 5);
WiFiManagerParameter deviceCodeParameter("device_code", "Device's code", "", 6);
WiFiManagerParameter deviceNameParameter("device_name", "Device's name", "", 50);

/* -------------------------------------------- */

WebsocketsClient websocketClient;

/* -------------------------------------------- */

#define LED_CLK_PIN A0
#define LED_DATA_PIN A1

ChainableLED led(LED_CLK_PIN, LED_DATA_PIN, 1);

#define GROUND_HUMIDITY_SENSOR_PIN A2
#define GROUND_HUMIDITY_SENSOR_MAX_VALUE 700

#define LIGHT_SENSOR_PIN A4

#define TEMPERATURE_HUMDITY_SENSOR_TYPE DHT22
#define TEMPERATURE_HUMDITY_SENSOR_PIN D2
DHT temperatureHumiditySensor(TEMPERATURE_HUMDITY_SENSOR_PIN, TEMPERATURE_HUMDITY_SENSOR_TYPE);

#define WATER_PUMP_PIN D4
#define WATER_LEVEL_PERCENT_MIN_FOR_PUMP 30

/* -------------------------------------------- */

#define HALF_MINUTE_TIMER_NUMBER 0

// This values equal to 30 seconds for the timer
#define HALF_MINUTE_TIMER_PRESCALER 65536
#define HALF_MINUTE_TIMER_TICKS 36621

hw_timer_t *halfMinuteTimer = NULL;

int currentHalfMinute = 0;
bool isCurrentHalfMinuteTimerProcessed = true;

#define LED_FLASH_TIMER_NUMBER 1

// This values equal to a half second for the timer
#define LED_FLASH_TIMER_PRESCALER 1000
#define LED_FLASH_TIMER_TICKS 40000

hw_timer_t *ledFlashTimer = NULL;

bool isCurrentLedFlashTimerProcessed = true;

#define WATER_PUMP_TIMER_NUMBER 2

// This values equal to a 15 seconds for the timer
#define WATER_PUMP_TIMER_PRESCALER 30000
#define WATER_PUMP_TIMER_TICKS 40000

hw_timer_t *waterPumpTimer = NULL;

bool isCurrentWaterPumpTimerProcessed = true;

/* -------------------------------------------- */

#define WATER_LEVEL_SENSOR_LOW_SECTIONS_ADDRESS 0x77
#define WATER_LEVEL_SENSOR_LOW_SECTIONS_COUNT 8

#define WATER_LEVEL_SENSOR_HIGH_SECTIONS_ADDRESS 0x78
#define WATER_LEVEL_SENSOR_HIGH_SECTIONS_COUNT 12

#define WATER_LEVEL_SENSOR_SECTION_ENABLING_THRESHOLD 200

/* -------------------------------------------- */

String deviceToken = "";
bool isDeviceConnectedAndRegistered = false;

int currentlyProcessedLedFlashTimersCount = 0;

/* -------------------------------------------- */

void setup() {
  Serial.begin(115200);

  Wire.begin();
  
  pinMode(WATER_PUMP_PIN, OUTPUT);

  temperatureHumiditySensor.begin();

  led.setColorRGB(0, 255, 255, 255);

  configureWifiPortal();
  startWifiPortal();

  configureWebsocketClient();
  connectWebsocketClient();

  setupHalfMinuteTimer();
  setupLedFlashTimer();
  setupWaterPumpTimer();

  enableHalfMinuteTimer();
}

void loop() {
  websocketClient.poll();

  if (!isDeviceConnectedAndRegistered) return;

  if (currentHalfMinute == 1 && !isCurrentHalfMinuteTimerProcessed) {
    isCurrentHalfMinuteTimerProcessed = true;

    processSensorDataSending();
  }

  if (!isCurrentLedFlashTimerProcessed) {
    isCurrentLedFlashTimerProcessed = true;

    handleLedFlash();

    currentlyProcessedLedFlashTimersCount++;
  }

  if (currentlyProcessedLedFlashTimersCount >= 10) {
    currentlyProcessedLedFlashTimersCount = 0;
    
    disableLedFlashTimer();
  }

  if (!isCurrentWaterPumpTimerProcessed) {
    isCurrentWaterPumpTimerProcessed = true;

    disableWaterPump();
  }
}

/* -------------------------------------------- */

void configureWifiPortal () {
  wifiPortal.setDebugOutput(false);
  
  wifiPortal.addParameter(&apiServerHostParameter);
  wifiPortal.addParameter(&apiServerPortParameter);
  wifiPortal.addParameter(&deviceCodeParameter);
  wifiPortal.addParameter(&deviceNameParameter);
}

void startWifiPortal() {
  bool isConnected = wifiPortal.startConfigPortal(WIFI_PORTAL_NAME, WIFI_PORTAL_PASSWORD);

  if (!isConnected) {
    led.setColorRGB(0, 255, 0, 0);
  } 
  else {
    led.setColorRGB(0, 0, 0, 255);
  }
}

/* -------------------------------------------- */

void onWebsocketMessageCallback(WebsocketsMessage message) {
    JsonDocument jsonMessage;
    deserializeJson(jsonMessage, message.data());

    const char* messageEvent = jsonMessage["event"].as<const char*>();
    JsonObjectConst messageData(jsonMessage["data"].as<JsonObjectConst>());

    if (strcmp(messageEvent, "register") == 0) {
      logMessage("DEVICE REGISTERED");

      deviceToken = messageData["token"].as<const char*>();
      isDeviceConnectedAndRegistered = true;
      
      led.setColorRGB(0, 0, 255, 0);
    } else if (strcmp(messageEvent, "flash-led") == 0) {
      logMessage("LED FLASH TRIGGERED");

      enableLedFlashTimer();
    } else if (strcmp(messageEvent, "water") == 0) {
      logMessage("WATER PUMP TRIGGERED");

      enableWaterPump();
    }
}

void onWebsocketEventCallback(WebsocketsEvent event, String data) {
  if (event == WebsocketsEvent::ConnectionOpened) {
    logMessage("SERVER API CONNEXION OPENED");
    
    registerDevice();
  } else if (event == WebsocketsEvent::ConnectionClosed) {
    die("SERVER API CONNEXION CLOSED");
  }
}

void configureWebsocketClient() {
  websocketClient.onMessage(onWebsocketMessageCallback);
  websocketClient.onEvent(onWebsocketEventCallback);
}

void connectWebsocketClient() {
  String apiServerHost = apiServerHostParameter.getValue();
  String apiServerPort = apiServerPortParameter.getValue();

  long convertedApiServerPort = atoi(apiServerPort.c_str());

  websocketClient.connect(apiServerHost, convertedApiServerPort, "/");
}

void sendWebsocketMessage(String event, JsonObjectConst dataJson) {
  DynamicJsonDocument finalMessageJson(256);

  finalMessageJson["event"] = event;
  
  JsonObject nestedDataJson = finalMessageJson.createNestedObject("data");
  nestedDataJson.set(dataJson);
  
  String serializedJson;

  serializeJson(finalMessageJson, serializedJson);

  websocketClient.send(serializedJson);
}

void registerDevice() {
  DynamicJsonDocument deviceRegisteringInput(128);

  deviceRegisteringInput["code"] = deviceCodeParameter.getValue();
  deviceRegisteringInput["name"] = deviceNameParameter.getValue();

  sendWebsocketMessage("register", deviceRegisteringInput.as<JsonObjectConst>());
}

void sendSensorDataMessage(float value, const char* const dataType) {
  DynamicJsonDocument deviceSensorDataInput(128);

  deviceSensorDataInput["token"] = deviceToken;
  deviceSensorDataInput["dataType"] = dataType;
  deviceSensorDataInput["value"] = value;

  sendWebsocketMessage("sensor-data", deviceSensorDataInput.as<JsonObjectConst>());
}

void processSensorDataSending() {
  float groundHumidity = getGroundHumidityPercent();

  sendSensorDataMessage(groundHumidity, "GROUND_HUMIDITY");
  
  int luminosity = getLuminosityValue();

  sendSensorDataMessage(luminosity, "LUMINOSITY");
  
  float temperature = getTemperatureValue();

  sendSensorDataMessage(temperature, "TEMPERATURE");

  float waterLevel = getWaterLevelSensorPercent();

  sendSensorDataMessage(waterLevel, "WATER_LEVEL");

  logMessage("SENSOR DATA SENDED");
}

/* -------------------------------------------- */

void IRAM_ATTR onHalfMinuteTimerTriggering() {
  currentHalfMinute = (currentHalfMinute + 1) % 2;

  isCurrentHalfMinuteTimerProcessed = false;
}

void setupHalfMinuteTimer() {
  halfMinuteTimer = timerBegin(HALF_MINUTE_TIMER_NUMBER, HALF_MINUTE_TIMER_PRESCALER, true);
  
  timerAttachInterrupt(halfMinuteTimer, &onHalfMinuteTimerTriggering, true);
  timerAlarmWrite(halfMinuteTimer, HALF_MINUTE_TIMER_TICKS, true);
}

void enableHalfMinuteTimer() {
  timerAlarmEnable(halfMinuteTimer);
}

void disableHalfMinuteTimer() {
  timerAlarmDisable(halfMinuteTimer);
}

void IRAM_ATTR onLedFlashTimerTriggering() {  
  isCurrentLedFlashTimerProcessed = false;
}

void setupLedFlashTimer() {
  ledFlashTimer = timerBegin(LED_FLASH_TIMER_NUMBER, LED_FLASH_TIMER_PRESCALER, true);
  
  timerAttachInterrupt(ledFlashTimer, &onLedFlashTimerTriggering, true);
  timerAlarmWrite(ledFlashTimer, LED_FLASH_TIMER_TICKS, true);
}

void enableLedFlashTimer() {
  timerRestart(ledFlashTimer);
  timerAlarmEnable(ledFlashTimer);
}

void disableLedFlashTimer() {
  timerAlarmDisable(ledFlashTimer);
}

void IRAM_ATTR onWaterPumpTimerTriggering() {  
  isCurrentWaterPumpTimerProcessed = false;
}

void setupWaterPumpTimer() {
  waterPumpTimer = timerBegin(WATER_PUMP_TIMER_NUMBER, WATER_PUMP_TIMER_PRESCALER, true);
  
  timerAttachInterrupt(waterPumpTimer, &onWaterPumpTimerTriggering, true);
  timerAlarmWrite(waterPumpTimer, WATER_PUMP_TIMER_TICKS, true);
}

void enableWaterPumpTimer() {
  timerRestart(waterPumpTimer);
  timerAlarmEnable(waterPumpTimer);
}

void disableWaterPumpTimer() {
  timerAlarmDisable(waterPumpTimer);
}

/* -------------------------------------------- */

void handleLedFlash() {
  int currentLedFlashMode = currentlyProcessedLedFlashTimersCount % 2;

  if (currentLedFlashMode == 0) {
    led.setColorRGB(0, 0, 0, 0);
  } else {
    led.setColorRGB(0, 0, 255, 0);
  }
}

int getGroundHumidityValue() {
  return analogRead(GROUND_HUMIDITY_SENSOR_PIN);
}

float getGroundHumidityPercent() {
  int groundHumidityValue = getGroundHumidityValue();

  float groundHumidityPercent = (static_cast<float>(groundHumidityValue) / GROUND_HUMIDITY_SENSOR_MAX_VALUE) * 100.0;

  return groundHumidityPercent;
}

int getLuminosityValue() {
  return analogRead(LIGHT_SENSOR_PIN);
}

float getTemperatureValue() {
  float temperatureHumidityValues[2] = {0};

  temperatureHumiditySensor.readTempAndHumidity(temperatureHumidityValues);

  return temperatureHumidityValues[1];
}

void enableWaterPump() {
  float waterLevel = getWaterLevelSensorPercent();

  if (waterLevel < WATER_LEVEL_PERCENT_MIN_FOR_PUMP) return die("NOT ENOUGH WATER");

  digitalWrite(WATER_PUMP_PIN, HIGH);

  enableWaterPumpTimer();
}

void disableWaterPump() {
  digitalWrite(WATER_PUMP_PIN, LOW);

  disableWaterPumpTimer();
}

/* -------------------------------------------- */

void waitForWaterLevelSensorSectionsData(uint8_t dataAddress, uint8_t dataCount) {
  Wire.requestFrom(dataAddress, dataCount);

  while (Wire.available() != dataCount);
}

unsigned char* getWaterLevelSensorSectionsData(uint8_t dataAddress, uint8_t dataCount) {
  unsigned char* data = new unsigned char[dataCount];

  waitForWaterLevelSensorSectionsData(dataAddress, dataCount);

  for (int i = 0; i < dataCount; i++) {
    data[i] = Wire.read();
  }

  return data;
}

int getWaterLevelSensorEnabledSectionsCount() {
  unsigned char* lowSectionsData = getWaterLevelSensorSectionsData(WATER_LEVEL_SENSOR_LOW_SECTIONS_ADDRESS, WATER_LEVEL_SENSOR_LOW_SECTIONS_COUNT);
  unsigned char* highSectionsData = getWaterLevelSensorSectionsData(WATER_LEVEL_SENSOR_HIGH_SECTIONS_ADDRESS, WATER_LEVEL_SENSOR_HIGH_SECTIONS_COUNT);

  int enabledSectionsCount = 0;

  for (int lowSectionIndex = 0; lowSectionIndex < WATER_LEVEL_SENSOR_LOW_SECTIONS_COUNT; lowSectionIndex++) {
    if (lowSectionsData[lowSectionIndex] > WATER_LEVEL_SENSOR_SECTION_ENABLING_THRESHOLD)
      enabledSectionsCount++;
  }

  for (int highSectionIndex = 0; highSectionIndex < WATER_LEVEL_SENSOR_HIGH_SECTIONS_COUNT; highSectionIndex++) {
    if (highSectionsData[highSectionIndex] > WATER_LEVEL_SENSOR_SECTION_ENABLING_THRESHOLD)
      enabledSectionsCount++;
  }

  delete lowSectionsData;
  delete highSectionsData;

  return enabledSectionsCount;
}

float getWaterLevelSensorPercent() {
  int enabledSectionsCount = getWaterLevelSensorEnabledSectionsCount();

  int totalSectionsCount = WATER_LEVEL_SENSOR_LOW_SECTIONS_COUNT + WATER_LEVEL_SENSOR_HIGH_SECTIONS_COUNT;

  float waterLevelSensorPercent = (static_cast<float>(enabledSectionsCount) / totalSectionsCount) * 100.0;

  return waterLevelSensorPercent;
}

/* -------------------------------------------- */

void die(String reason) {
  logMessage("DIE BECAUSE " + reason);
  
  led.setColorRGB(0, 255, 0, 0);
  
  deviceToken = "";
  isDeviceConnectedAndRegistered = false;

  currentlyProcessedLedFlashTimersCount = 0;

  disableHalfMinuteTimer();
  disableLedFlashTimer();
  disableWaterPumpTimer();

  digitalWrite(WATER_PUMP_PIN, LOW);
}

void logMessage(String message) {
  Serial.println("[" + message + "]");
}
