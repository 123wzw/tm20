import json
import time
import random
import math
from paho.mqtt import client as mqtt_client

BROKER = 'localhost'
PORT = 1883
TOPIC_TEMPLATE = 'sensors/{device_id}/vibration'
CLIENT_ID = f'python-mqtt-simulator-{random.randint(0, 1000)}'

SAMPLE_RATE = 1000
SAMPLE_COUNT = 1024
DEVICES = ['motor-001', 'motor-002', 'pump-001']

def generate_vibration_data(device_id: str) -> dict:
    timestamp = int(time.time() * 1000)
    
    base_freq = {
        'motor-001': 50,
        'motor-002': 75,
        'pump-001': 30,
    }.get(device_id, 50)
    
    samples = []
    for i in range(SAMPLE_COUNT):
        t = i / SAMPLE_RATE
        signal = (
            math.sin(2 * math.pi * base_freq * t) * 0.5 +
            math.sin(2 * math.pi * base_freq * 2 * t) * 0.3 +
            math.sin(2 * math.pi * base_freq * 3 * t) * 0.15 +
            random.gauss(0, 0.05)
        )
        samples.append(signal)
    
    return {
        'device_id': device_id,
        'timestamp': timestamp,
        'samples': samples,
        'sample_rate': SAMPLE_RATE,
    }

def connect_mqtt() -> mqtt_client.Client:
    def on_connect(client, userdata, flags, rc):
        if rc == 0:
            print('Connected to MQTT Broker!')
        else:
            print(f'Failed to connect, return code {rc}\n')

    client = mqtt_client.Client(CLIENT_ID)
    client.on_connect = on_connect
    client.connect(BROKER, PORT)
    return client

def publish(client: mqtt_client.Client):
    interval = 0.5
    
    while True:
        for device_id in DEVICES:
            data = generate_vibration_data(device_id)
            topic = TOPIC_TEMPLATE.format(device_id=device_id)
            msg = json.dumps(data)
            
            result = client.publish(topic, msg)
            
            status = result[0]
            if status == 0:
                print(f'Sent data to {topic}')
            else:
                print(f'Failed to send message to topic {topic}')
        
        time.sleep(interval)

def run():
    client = connect_mqtt()
    client.loop_start()
    publish(client)

if __name__ == '__main__':
    run()
