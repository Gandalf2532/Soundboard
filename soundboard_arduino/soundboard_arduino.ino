#include "Arduino.h"

int Buttons[] = {7, 6, 4, 5}; // Pin 2 -> 5 verschoben, war von Encoder belegt
const int numButtons = sizeof(Buttons) / sizeof(Buttons[0]);

const int ENC1_A = 2;  // muss Interrupt-Pin sein (INT0)
const int ENC1_B = 8;  // beliebiger digitaler Pin
volatile int8_t enc1Delta = 0;

const int ENC2_A = 3;  // muss Interrupt-Pin sein (INT1)
const int ENC2_B = 9;  // beliebiger digitaler Pin
volatile int8_t enc2Delta = 0;

const uint8_t SYNC_BYTE = 0xAA;

void readEncoder1() {
  bool a = digitalRead(ENC1_A);
  bool b = digitalRead(ENC1_B);
  if (a == b) enc1Delta++; else enc1Delta--;
}

void readEncoder2() {
  bool a = digitalRead(ENC2_A);
  bool b = digitalRead(ENC2_B);
  if (a == b) enc2Delta++; else enc2Delta--;
}

void setup() {
  for (int i = 0; i < numButtons; i++) {
    pinMode(Buttons[i], INPUT_PULLUP);
  }
  pinMode(ENC1_A, INPUT_PULLUP);
  pinMode(ENC1_B, INPUT_PULLUP);
  pinMode(ENC2_A, INPUT_PULLUP);
  pinMode(ENC2_B, INPUT_PULLUP);

  attachInterrupt(digitalPinToInterrupt(ENC1_A), readEncoder1, CHANGE);
  attachInterrupt(digitalPinToInterrupt(ENC2_A), readEncoder2, CHANGE);

  Serial.begin(9600);
}

void loop() {
  uint8_t buttonByte = 0;
  for (int i = 0; i < numButtons; i++) {
    if (!digitalRead(Buttons[i])) {
      buttonByte |= (1 << i);
    }
  }

  noInterrupts();
  int8_t e1 = enc1Delta;
  int8_t e2 = enc2Delta;
  enc1Delta = 0;
  enc2Delta = 0;
  interrupts();

  Serial.write(SYNC_BYTE);
  Serial.write(buttonByte);
  Serial.write((uint8_t)e1);
  Serial.write((uint8_t)e2);

  handleIncomingCommands();
  delay(50);
}

void handleIncomingCommands() {
  if (Serial.available() == 0) return;

  uint8_t cmd = Serial.read();
  switch (cmd) {
    case 0x01:
      // display.clear();
      break;
    case 0x02: {
      while (Serial.available() < 2);
      uint8_t col = Serial.read();
      uint8_t row = Serial.read();
      // display.setCursor(col, row);
      break;
    }
    case 0x03: {
      while (Serial.available() < 1);
      uint8_t len = Serial.read();
      while (Serial.available() < len);
      char text[len + 1];
      for (int i = 0; i < len; i++) text[i] = Serial.read();
      text[len] = '\0';
      // display.print(text);
      break;
    }
  }
}