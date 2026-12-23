/* 主机单元测试骨架(Unity)。测纯逻辑: 协议解析/状态机/CRC/环形缓冲。
 * 硬件访问切在 HAL 接口后, 主机上用 CMock 生成 mock 或手写 fake。
 * 构建必须带: -Wall -Wextra -Werror -fsanitize=address,undefined
 * Ceedling: ceedling test:all ; 或 CMake/CTest 同等接法。
 */
#include "unity.h"
/* #include "protocol.h"  被测模块 */
/* #include "mock_i2c_hal.h"  CMock 生成的硬件边界 mock */

void setUp(void) {}
void tearDown(void) {}

void test_placeholder_replace_me(void)
{
    /* 例: TEST_ASSERT_EQUAL_HEX8(0x2A, crc8((const uint8_t *)"123456789", 9)); */
    TEST_ASSERT_TRUE(1);
}

int main(void)
{
    UNITY_BEGIN();
    RUN_TEST(test_placeholder_replace_me);
    return UNITY_END();
}
