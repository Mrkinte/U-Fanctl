# U-Fanctl 万由U-NAS风扇控制软件

## 项目简介

这是一款为万由HS-201P、HS-401P开发的、适配飞牛FnOS的风扇控制软件。众所周知，HS-201P自带的风扇满速运行时噪音较大，安装其他NAS系统后会默认满速运行。使用该软件后，可以手动设置温度曲线，实现自动调节风扇转速。

## 使用方法

- 下载 [u-fanctl.fpk](https://github.com/Mrkinte/U-Fanctl/releases/latest)

- 打开飞牛OS的 ```应用中心``` -> ```手动安装``` （位于左下角），根据提示信息进行安装即可。

## 和 V1 版本的不同

- 接入飞牛网关，集成到飞牛桌面中，无需登录密码。

- 使用`Rust`重构了后端，安装包体积大幅缩减，仅`1.7MB`，运行时内存占用大幅缩减，仅`4.9MB`。

- 重新优化了前端UI，布局更加合理，增强了移动端的适配。

## 预览

![DesktopSample](https://github.com/Mrkinte/U-Fanctl/blob/main/docs/DesktopSample.png?raw=true)

![MobileSample](https://github.com/Mrkinte/U-Fanctl/blob/main/docs/MobileSample.jpg?raw=true)