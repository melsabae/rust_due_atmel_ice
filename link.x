EXTERN(Default_Handler);
ENTRY(Reset);


PROVIDE(Reset_Handler = Reset);
PROVIDE(NMI_Handler = Default_Handler);
PROVIDE(HardFault_Handler = Default_Handler);
PROVIDE(MemManage_Handler = Default_Handler);
PROVIDE(BusFault_Handler = Default_Handler);
PROVIDE(UsageFault_Handler = Default_Handler);
PROVIDE(SVC_Handler = Default_Handler);
PROVIDE(PendSV_Handler = Default_Handler);
PROVIDE(SysTick_Handler = Default_Handler);
PROVIDE(SUPC_Handler = Default_Handler);
PROVIDE(RSTC_Handler = Default_Handler);
PROVIDE(RTC_Handler = Default_Handler);
PROVIDE(RTT_Handler = Default_Handler);
PROVIDE(WDT_Handler = Default_Handler);
PROVIDE(PMC_Handler = Default_Handler);
PROVIDE(EFC0_Handler = Default_Handler);
PROVIDE(EFC1_Handler = Default_Handler);
PROVIDE(UART_Handler = Default_Handler);
PROVIDE(SMC_Handler = Default_Handler);
PROVIDE(SDRAMC_Handler = Default_Handler);
PROVIDE(PIOA_Handler = Default_Handler);
PROVIDE(PIOB_Handler = Default_Handler);
PROVIDE(PIOC_Handler = Default_Handler);
PROVIDE(PIOD_Handler = Default_Handler);
PROVIDE(PIOE_Handler = Default_Handler);
PROVIDE(PIOF_Handler = Default_Handler);
PROVIDE(USART0_Handler = Default_Handler);
PROVIDE(USART1_Handler = Default_Handler);
PROVIDE(USART2_Handler = Default_Handler);
PROVIDE(USART3_Handler = Default_Handler);
PROVIDE(HSMCI_Handler = Default_Handler);
PROVIDE(TWI0_Handler = Default_Handler);
PROVIDE(TWI1_Handler = Default_Handler);
PROVIDE(SPI0_Handler = Default_Handler);
PROVIDE(SPI1_Handler = Default_Handler);
PROVIDE(SSC_Handler = Default_Handler);
PROVIDE(TC0_Handler = Default_Handler);
PROVIDE(TC1_Handler = Default_Handler);
PROVIDE(TC2_Handler = Default_Handler);
PROVIDE(TC3_Handler = Default_Handler);
PROVIDE(TC4_Handler = Default_Handler);
PROVIDE(TC5_Handler = Default_Handler);
PROVIDE(TC6_Handler = Default_Handler);
PROVIDE(TC7_Handler = Default_Handler);
PROVIDE(TC8_Handler = Default_Handler);
PROVIDE(PWM_Handler = Default_Handler);
PROVIDE(ADC_Handler = Default_Handler);
PROVIDE(DACC_Handler = Default_Handler);
PROVIDE(DMAC_Handler = Default_Handler);
PROVIDE(UOTGHS_Handler = Default_Handler);
PROVIDE(TRNG_Handler = Default_Handler);
PROVIDE(EMAC_Handler = Default_Handler);
PROVIDE(CAN0_Handler = Default_Handler);
PROVIDE(CAN1_Handler = Default_Handler);

MEMORY
{
	FLASH (rx) : ORIGIN = 0x00080000, LENGTH = 512K
	SRAM (rwx) : ORIGIN = 0x20070000, LENGTH = 96K
}

/* 32 bit arch */
_WORD_SIZE_BYTES = 4;

/* full descending stack, address of the last word in SRAM */
msp = ORIGIN(SRAM) + LENGTH(SRAM) - _WORD_SIZE_BYTES;

SECTIONS
{
    .text :
    {
        . = ALIGN(_WORD_SIZE_BYTES);
        _stext = .;

        /* MSP, main stack pointer, the address of the final word in SRAM */
        LONG(msp);
        /* the vector table itself */
        KEEP(*(.vector_table.exceptions .vector_table.interrupts))

        *(.text .text.*)

        . = ALIGN(_WORD_SIZE_BYTES);
        _etext = .;
    } > FLASH

    /* static constants */
    .rodata :
    {
        . = ALIGN(_WORD_SIZE_BYTES);
        _srodata = .;

       *(.rodata .rodata.*);

        . = ALIGN(_WORD_SIZE_BYTES);
        _erodata = .;
    } > FLASH

    /* static mutables, initialized */
    .data : AT(ADDR(.rodata) + SIZEOF(.rodata))
    {
        . = ALIGN(_WORD_SIZE_BYTES);
        _sdata = .;

        *(.data .data.*);

        . = ALIGN(_WORD_SIZE_BYTES);
        _edata = .;
    } > SRAM

    _ldata = LOADADDR(.data);

    /* static mutables, uninitialized */
    .bss (NOLOAD) :
    {
        . = ALIGN(_WORD_SIZE_BYTES);
        _sbss = .;

        *(.bss .bss.*)

        . = ALIGN(_WORD_SIZE_BYTES);
        _ebss = .;
    } > SRAM


    /DISCARD/ :
    {
      *(.ARM.exidx* .gnu.linkonce.armexidx.*)
    }
}

_sztext = SIZEOF(.text) / _WORD_SIZE_BYTES;
_szrodata = SIZEOF(.rodata) / _WORD_SIZE_BYTES;
_szdata = _szrodata;
_szbss = SIZEOF(.bss) / _WORD_SIZE_BYTES;

