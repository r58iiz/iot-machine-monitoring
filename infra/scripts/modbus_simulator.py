import asyncio
import logging
import random

from pymodbus import ModbusDeviceIdentification
from pymodbus.server import ModbusTcpServer
from pymodbus.simulator import DataType, SimData, SimDevice

logging.basicConfig(format="%(asctime)s %(levelname)s %(message)s")
log = logging.getLogger(__name__)
log.setLevel(logging.INFO)

# Modbus holding-register addresses (1-based)
ADDR_TEMPERATURE = 1  # stored as tenths of a degree, e.g. 253 → 25.3 °C
ADDR_MOISTURE = 2  # stored as whole percent, e.g. 62 → 62 %


async def update_sensors(server: ModbusTcpServer) -> None:
    """Simulate sensor readings and push them into the server every 2 s."""
    log.info("Sensor simulation loop started.")
    while True:
        temp = random.randint(200, 350)  # 20.0 – 35.0 °C  (×10)
        moist = random.randint(40, 80)  # 40 – 80 %

        # device_id=0, func_code=3 (holding registers)
        await server.async_setValues(0, 3, ADDR_TEMPERATURE, [temp])
        await server.async_setValues(0, 3, ADDR_MOISTURE, [moist])

        log.info("Sensors updated → Temp: %.1f°C  Moisture: %d%%", temp / 10.0, moist)
        await asyncio.sleep(2)


async def run_server() -> None:
    # --- Data model ---
    # One SimDevice (slave id=0) with two holding registers at addresses 1 & 2
    simdata = SimData(
        address=ADDR_TEMPERATURE,
        count=2,
        values=0,
        datatype=DataType.REGISTERS,
    )
    device = SimDevice(id=0, simdata=[simdata])

    # --- Identity ---
    identity = ModbusDeviceIdentification()
    identity.VendorName = "IoT Simulator"
    identity.ProductCode = "SIM-001"
    identity.VendorUrl = "http://github.com/pymodbus-dev/pymodbus/"
    identity.ProductName = "Modbus Server Simulator"
    identity.ModelName = "Simulator"
    identity.MajorMinorRevision = "1.0"

    # --- Server ---
    server = ModbusTcpServer(
        device,
        identity=identity,
        address=("localhost", 5020),
    )

    asyncio.create_task(update_sensors(server))

    log.info("Modbus TCP server listening on localhost:5020")
    await server.serve_forever()


if __name__ == "__main__":
    asyncio.run(run_server())
